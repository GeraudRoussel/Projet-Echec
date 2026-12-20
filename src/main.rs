
mod board ;
mod affichage;
mod movement;
mod interface;

use std::io::{self, Write} ;
use crate::board::{board_init};
use crate::interface::{lire_coup};

fn main() {
    let mut b = board_init();

    loop {
        b.affichage();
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
                match b.jouer(dep, arr) {
                    Err(msg ) => {println!("{}",msg) ; 
                                                println!("Réessayer de jouer un coup valide");
                                                continue;}
                    Ok(_) => {}

                }
        }
    }
}

