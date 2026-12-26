
mod board ;
mod affichage;
mod movement;
mod interface;

use std::io::{self, Write} ;
use crate::board::{Piecetype, anti_j, board_init, from_fen, to_fen};
use crate::interface::{demander_promotion, lire_coup};

fn main() {
    let mut b = board_init();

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
                        
                        b.jouer(dep, arr, promotion).unwrap() ; //on joue le coup 
                        
                        if b.demi_coups>= 100 {
                            b.affichage();
                            println!("Nulle par règle des 50 coups !");
                            break;
                        }
                        if b.materiel_insuffisant() {

                            b.affichage();
                            println!("Nulle par manque de matériel !") ;
                            break;
                        }

                        if !b.a_coup_legal() {
                        //On vérifie que l'autre joueur pourra encore jouer

                            if b.est_en_echec(b.is_playing) {
                            // si l'adversaire ne peut plus jouer et est en échec :c'est finie !

                                b.affichage();
                                println!("Échec et mat ! Victoire des {:?}", anti_j(b.is_playing));
                            
                            }
                            
                            else {
                            // Sinon c'est qu'on est en position NULLE 

                                b.affichage();
                                println!("Pat : partie nulle.");
                            
                            }
                            
                            break;
                        }
                    }

                }
        }
    }
}

#[test]
fn aller_retour() {
    
        assert_eq!(from_fen(&to_fen(board_init())).unwrap(),board_init())
    
}

