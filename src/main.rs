
mod board ;
mod affichage;
mod movement;
mod interface;

use std::io::{self, Write} ;
use crate::board::{Piecetype, anti_j, board_init, from_fen, to_fen};
use crate::interface::{demander_promotion, lire_coup};

fn main() {
    /*
    let mut b = board_init();

    loop {
        b.affichage();
        if b.est_en_echec(b.is_playing) { println!("Échec !"); }
        println!("C'est au joueur {:?} de jouer !", b.is_playing) ;
        print!("> ") ;
        io::stdout().flush().unwrap();

        let mut s = String::new() ;
        match io::stdin().read_line(&mut s) {
            Ok(0) => break,
            Ok(_) => {},
            Err(e) => {eprintln!(" Mauvaise input : {e} "); break;}
        }

        if s.trim() == "quit" { break; }

        match lire_coup(&s) {
            None => {println!(" Veuillez entrer un coup au format valide, exemple : e2 e4") ; continue; }
            Some((dep,arr)) => 
                match b.coup_legal(dep, arr) {
                    Err(msg ) => {println!("{}",msg) ; 
                                                println!("Réessayer de jouer un coup valide");
                                                continue;}
                    Ok(_) => {
                        let promotion = 
                            if b.est_promotion(dep, arr) {
                                let Some(choix) = demander_promotion() else {break};
                                choix}
                            else {
                                Piecetype::Dame
                            } ;
                        
                        b.jouer(dep, arr, promotion).unwrap() ;

                        if !b.a_coup_legal() {
                            if b.est_en_echec(b.is_playing) {
                                b.affichage();
                                println!("Échec et mat ! Victoire des {:?}", anti_j(b.is_playing));
                            }
                            else {
                                b.affichage();
                                println!("Pat : partie nulle.");
                            }
                            break;
                        }
                    }

                }
        }
    }
    */
match from_fen(&to_fen(board_init())) {
    Err(e) => eprint!("{e}"),
    Ok(b) => b.affichage()
}

}

