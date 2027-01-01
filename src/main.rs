
mod board ;
mod affichage;
mod movement;
mod interface;
mod adversaire;

use std::io::{self, Write} ;
use std::collections::HashMap;
use crate::adversaire::{HValue, promotion_random};
use crate::board::{Board, Fin, Joueur, Piecetype, board_init, cle_position, from_fen, to_fen};
use crate::interface::{couple_to_str, demander_promotion, lire_coup};


fn main() {
    
    let mut b = board_init();
    let mut historique : HashMap<String, i32> = HashMap::new();
    historique.insert(cle_position(b),1) ;
    let mut memoire : Vec<Board> = Vec::new() ;

    loop {
        
        b.affichage();
        if b.est_en_echec(b.is_playing) { println!("Échec !"); }
        
        println!("C'est au joueur {:?} de jouer !", b.is_playing) ;
        print!("> ") ;
        
        io::stdout().flush().unwrap(); // on récupère l'instruction du joueur 

        let mut s = String::new() ;
        match io::stdin().read_line(&mut s) { //on vérifie que le joueur a bine donné une instruction
            Ok(0) => break,
            Ok(_) => {},
            Err(e) => {eprintln!(" Mauvaise input : {e} "); break;}
        }

        if s.trim() == "quit" { break; } //Commande de sortie de jeu

        if s.trim() == "fen" {println!("{}",to_fen(b)); continue;}  //Commande de récupération du fen de la position

        if s.trim() == "load" {

            println!("Ecrivez votre FEN ici") ;
            print!(">");
            io::stdout().flush().unwrap() ;

            let mut fen = String::new() ;

            match io::stdin().read_line(&mut fen) {
                Ok(0) => break,
                Ok(_) => {},
                Err(e) => {eprintln!(" Mauvaise input : {e} "); break;}
            }

            match from_fen(fen.trim()) {

                Ok(new) => {
                    b = new ;
                    memoire.clear();
                    historique.clear();
                    historique.insert(cle_position(b), 1);
                }
                Err(msg) => println!("{}",msg)
            }
            continue;
        }

        if s.trim() == "undo" {
                let Some(undo) = memoire.pop() else {println!("On ne peut pas revenir au coup d'avant dès le premier coup !"); continue} ;
                if let Some(n) = historique.get_mut(&cle_position(b)) {
                    *n -=1 ;
                    if *n ==0 {historique.remove(&cle_position(b));}
                }
                b = undo ;
                continue;
        }
        
        if s.trim() == "moves" {

            let mut liste : Vec<String> = Vec::new();
            let coups = b.coups_legaux();
            
            for (dep,arr) in coups {

                let mut c = String::new() ;
                let Ok(prem) = couple_to_str(dep) else {continue } ;
                let Ok(sec) = couple_to_str(arr) else {continue } ;

                c.push_str(&prem);
                c.push(' ');
                c.push_str(&sec);
                
                liste.push(c);

            }
            println!("{} coup : {} ", liste.len(), liste.join(" / "));
            continue ;
        }

        if s.trim() == "ordi rand" {

            let Some((dep,arr)) = b.coup_random() else { continue} ;
            memoire.push(b);
            b.jouer(dep, arr, promotion_random()).unwrap() ;
            
            if let Some(fin) = b.etat_fin(&mut historique) {
            
                b.affichage();
            
                match fin {
                    Fin::Mat(g) => println!("Échec et mat ! Victoire des {:?}", g),
                    Fin::Pat => println!("Pat : partie nulle."),
                    Fin::CinquanteCoups => println!("Nulle par règle des 50 coups !"),
                    Fin::Materiel => println!("Nulle par manque de matériel !"),
                    Fin::Repetition => println!("Nulle par répétition !"),
                }
            
                break;
            }
            continue 
        }

        if s.trim() == "ordi minmax" {

            let mut max = true;
            let alpha = HValue::NegInf ;
            let beta = HValue::PosInf;

            if b.is_playing == Joueur::Noir { max = false}

            if let (_,Some((dep,arr))) = b.min_max(4, alpha, beta, max) {
                
                memoire.push(b);
                b.jouer(dep, arr, Piecetype::Dame).unwrap() ;
                
                
                
                if let Some(fin) = b.etat_fin(&mut historique) {
                
                    b.affichage();
                
                    match fin {
                        Fin::Mat(g) => println!("Échec et mat ! Victoire des {:?}", g),
                        Fin::Pat => println!("Pat : partie nulle."),
                        Fin::CinquanteCoups => println!("Nulle par règle des 50 coups !"),
                        Fin::Materiel => println!("Nulle par manque de matériel !"),
                        Fin::Repetition => println!("Nulle par répétition !"),
                    }
                
                    break;
                }
            continue;
            }
            continue ;
            
        }


        match lire_coup(&s) {
            
            None => {println!(" Veuillez entrer un coup au format valide, exemple : e2 e4") ; continue; }
            
            Some((dep,arr)) => 
            
                match b.coup_legal(dep, arr) {
            
                    Err(msg ) => {
                        
                        println!("{}",msg) ; 
                        println!("Réessayer de jouer un coup valide");
                        continue;
                    
                    }
            
                    Ok(_) => {
            
                        let promotion = 
                        //on vérifie qu'aucune promotion n'a lieu pendant le tour

                            if b.est_promotion(dep, arr) {
            
                                let Some(choix) = demander_promotion() else {break};
                                choix}
            
                            else {
            
                                Piecetype::Dame
                            } ;
                        
                        memoire.push(b);

                        b.jouer(dep, arr, promotion).unwrap() ; //on joue le coup 

                        if let Some(fin) = b.etat_fin(&mut historique) {
                            
                            b.affichage();
                            
                            match fin {
                                Fin::Mat(g) => println!("Échec et mat ! Victoire des {:?}", g),
                                Fin::Pat => println!("Pat : partie nulle."),
                                Fin::CinquanteCoups => println!("Nulle par règle des 50 coups !"),
                                Fin::Materiel => println!("Nulle par manque de matériel !"),
                                Fin::Repetition => println!("Nulle par répétition !"),
                            }
                            
                            break;}
                    }
                }
        }

    }
}

