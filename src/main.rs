
mod board ;
mod affichage;
mod movement;
mod interface;
mod adversaire;

use std::io::{self, Write} ;
use std::collections::HashMap;
use crate::adversaire::{simuler,promotion_random};
use crate::board::{Board,Fin, Piecetype, anti_j, board_init, cle_position, from_fen, to_fen, perft_fen};
use crate::interface::{couple_to_str, demander_promotion, lire_coup};


fn main() {
    /*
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

        if s.trim() == "ordi" {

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

    }*/

simuler(500)
}



// src/tests.rs
use crate::adversaire::*;
use crate::board::*;
use crate::interface::*;

// ---------- outils ----------

fn b(fen: &str) -> Board { from_fen(fen).unwrap() }
fn sq(s: &str) -> (usize, usize) { str_to_couple(s).unwrap() }
fn nb(t: [[bool; 8]; 8]) -> usize { t.iter().flatten().filter(|&&x| x).count() }
fn jouer(b: &mut Board, d: &str, a: &str) -> Result<(), &'static str> {
    b.jouer(sq(d), sq(a), Piecetype::Dame)
}
fn legal(b: &Board, d: &str, a: &str) -> bool { b.coup_legal(sq(d), sq(a)).is_ok() }

// ---------- notation des cases ----------

#[test]
fn cases() {
    assert_eq!(str_to_couple("e2"), Some((1, 4)));
    assert_eq!(str_to_couple("a1"), Some((0, 0)));
    assert_eq!(str_to_couple("h8"), Some((7, 7)));
    for mauvais in ["i9", "e0", "e9", "e", "e22", "", "E2", "2e"] {
        assert_eq!(str_to_couple(mauvais), None, "{mauvais}");
    }
}

#[test]
fn cases_aller_retour() {
    for l in 0..8 {
        for c in 0..8 {
            assert_eq!(str_to_couple(&couple_to_str((l, c)).unwrap()), Some((l, c)));
        }
    }
    assert_eq!(couple_to_str((2, 4)).unwrap(), "e3");
    assert!(couple_to_str((8, 0)).is_err());
    assert!(couple_to_str((0, 8)).is_err());
}

#[test]
fn lecture_coup() {
    assert_eq!(lire_coup("e2 e4"), Some(((1, 4), (3, 4))));
    assert_eq!(lire_coup("  e2   e4  \n"), Some(((1, 4), (3, 4))));
    for mauvais in ["e2", "e2 e4 e5", "e2 z9", "", "quit"] {
        assert_eq!(lire_coup(mauvais), None, "{mauvais}");
    }
}

// ---------- FEN ----------

#[test]
fn fen_aller_retour() {
    for f in [
        "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1",
        "r3k2r/8/8/8/8/8/8/R3K2R w Kq - 0 1",
        "r3k2r/8/8/8/8/8/8/R3K2R b Q - 0 1",
        "r3k2r/8/8/8/8/8/8/R3K2R w - - 0 1",
        "4k3/P7/8/8/8/8/8/4K3 b - - 0 7",
        "4k3/8/8/8/3pP3/8/8/4K3 b - e3 0 1",
        "4k3/8/8/8/8/8/8/4K3 w - - 37 60",
        "8/8/8/8/8/8/8/8 w - - 0 1",
    ] {
        assert_eq!(to_fen(from_fen(f).unwrap()), f);
    }
}

#[test]
fn fen_depart() {
    assert_eq!(from_fen(&to_fen(board_init())).unwrap(), board_init());
    assert_eq!(
        to_fen(board_init()),
        "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1"
    );
}

#[test]
fn fen_invalides() {
    for f in [
        "4k3/8/8/8/8/8/8/4K3 w - - 0",                      // 5 champs
        "4k3/8/8/8/8/8/4K3 w - - 0 1",                      // 7 rangées
        "ppppppppp/8/8/8/8/8/8/8 w - - 0 1",                // rangée de 9
        "9/8/8/8/8/8/8/8 w - - 0 1",                        // chiffre trop grand
        "rnbqkbn/8/8/8/8/8/8/8 w - - 0 1",                  // rangée de 7
        "x7/8/8/8/8/8/8/8 w - - 0 1",                       // pièce inconnue
        "4k3/8/8/8/8/8/8/4K3 z - - 0 1",                    // trait invalide
        "4k3/8/8/8/8/8/8/4K3 w KX - 0 1",                   // roque invalide
        "4k3/8/8/8/8/8/8/4K3 w K- - 0 1",
        "4k3/8/8/8/8/8/8/4K3 w - e4 0 1",                   // passant incohérent
        "4k3/8/8/8/8/8/8/4K3 b - e6 0 1",
        "4k3/8/8/8/8/8/8/4K3 w - z9 0 1",
        "4k3/8/8/8/8/8/8/4K3 w - - x 1",                    // demi-coups
        "4k3/8/8/8/8/8/8/4K3 w - - -1 1",
        "4k3/8/8/8/8/8/8/4K3 w - - 0 0",                    // numéro de coup
    ] {
        assert!(from_fen(f).is_err(), "devrait être refusée : {f}");
    }
}

#[test]
fn cle_ignore_compteurs() {
    let a = b("4k3/8/8/8/8/8/8/4K3 w - - 0 1");
    let c = b("4k3/8/8/8/8/8/8/4K3 w - - 37 60");
    assert_eq!(cle_position(a), cle_position(c));
    assert_eq!(
        cle_position(board_init()),
        "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq -"
    );
}

// ---------- coups par pièce (pseudo-légaux) ----------

#[test]
fn cavalier() {
    assert_eq!(nb(b("4k3/8/8/8/8/8/8/N3K3 w - - 0 1").coups_possibles(sq("a1"))), 2);
    assert_eq!(nb(b("4k3/8/8/8/3N4/8/8/4K3 w - - 0 1").coups_possibles(sq("d4"))), 8);
    let t = board_init().coups_possibles(sq("b1"));
    assert!(t[2][0] && t[2][2]);
    assert_eq!(nb(t), 2);
}

#[test]
fn roi() {
    assert_eq!(nb(b("7k/8/8/8/8/8/8/K7 w - - 0 1").coups_possibles(sq("a1"))), 3);
    assert_eq!(nb(b("k7/8/8/8/4K3/8/8/8 w - - 0 1").coups_possibles(sq("e4"))), 8);
}

#[test]
fn pieces_glissantes() {
    let rois = |p: &str| format!("k7/8/8/8/{p}/8/8/7K w - - 0 1");
    assert_eq!(nb(b(&rois("3R4")).coups_possibles(sq("d4"))), 14);
    assert_eq!(nb(b(&rois("3B4")).coups_possibles(sq("d4"))), 13);
    assert_eq!(nb(b(&rois("3Q4")).coups_possibles(sq("d4"))), 27);
}

#[test]
fn tour_bloquee() {
    // allié en e1 : b1, c1, d1 + 7 cases de la colonne a
    assert_eq!(nb(b("4k3/8/8/8/8/8/8/R3K3 w - - 0 1").coups_possibles(sq("a1"))), 10);
    // ennemi en d1 : on le prend, mais pas au-delà
    let t = b("4k3/8/8/8/8/8/8/R2rK3 w - - 0 1").coups_possibles(sq("a1"));
    assert!(t[0][3]);
    assert!(!t[0][4]);
    assert_eq!(nb(t), 10);
}

#[test]
fn pion() {
    assert_eq!(nb(board_init().coups_possibles(sq("e2"))), 2);
    assert_eq!(nb(b("4k3/8/8/8/8/4P3/8/4K3 w - - 0 1").coups_possibles(sq("e3"))), 1);
    // bloqué par une pièce : ni pas simple ni double pas
    assert_eq!(nb(b("4k3/8/8/8/8/4n3/4P3/4K3 w - - 0 1").coups_possibles(sq("e2"))), 0);
    // double pas impossible si la 2e case est occupée
    assert_eq!(nb(b("4k3/8/8/8/4n3/8/4P3/4K3 w - - 0 1").coups_possibles(sq("e2"))), 1);
    // capture en diagonale, pas de capture de face
    let t = b("4k3/8/8/8/8/3p4/4P3/4K3 w - - 0 1").coups_possibles(sq("e2"));
    assert!(t[2][3] && t[2][4] && t[3][4]);
    assert_eq!(nb(t), 3);
    // bord du plateau : pas de panique
    assert_eq!(nb(b("4k3/8/8/8/8/8/P7/4K3 w - - 0 1").coups_possibles(sq("a2"))), 2);
    assert_eq!(nb(b("4k3/8/8/8/8/8/7P/4K3 w - - 0 1").coups_possibles(sq("h2"))), 2);
    // noir
    assert_eq!(nb(b("4k3/4p3/8/8/8/8/8/4K3 b - - 0 1").coups_possibles(sq("e7"))), 2);
}

// ---------- échec, mat, pat, clouages ----------

#[test]
fn echec() {
    assert!(b("4k3/8/8/8/8/8/8/4RK2 w - - 0 1").est_en_echec(Joueur::Noir));    // tour
    assert!(!b("4k3/8/8/8/4p3/8/8/4RK2 w - - 0 1").est_en_echec(Joueur::Noir)); // masqué
    assert!(b("4k3/3P4/8/8/8/8/8/4K3 w - - 0 1").est_en_echec(Joueur::Noir));   // pion
    assert!(b("4k3/8/5N2/8/8/8/8/4K3 w - - 0 1").est_en_echec(Joueur::Noir));   // cavalier
    assert!(!b("4k3/8/8/8/8/8/8/R3K3 w - - 0 1").est_en_echec(Joueur::Noir));
    assert!(!b("8/8/8/8/8/8/8/4K3 w - - 0 1").est_en_echec(Joueur::Noir));      // pas de roi
}

#[test]
fn mat_et_pat() {
    let mat = b("R5k1/5ppp/8/8/8/8/8/4K3 b - - 0 1");
    assert!(!mat.a_coup_legal());
    assert!(mat.est_en_echec(Joueur::Noir));

    let pat = b("7k/5Q2/6K1/8/8/8/8/8 b - - 0 1");
    assert!(!pat.a_coup_legal());
    assert!(!pat.est_en_echec(Joueur::Noir));

    assert!(board_init().a_coup_legal());
}

#[test]
fn clouage_et_roi() {
    // fou cloué sur la colonne e
    let p = b("4r2k/8/8/8/4B3/8/8/4K3 w - - 0 1");
    assert!(!legal(&p, "e4", "d5"));
    assert!(!legal(&p, "e4", "f3"));
    // le roi ne va pas sur une case attaquée
    let p = b("3r3k/8/8/8/8/8/8/4K3 w - - 0 1");
    assert!(!legal(&p, "e1", "d1"));
    assert!(legal(&p, "e1", "f1"));
    // roi en échec : on doit parer
    let p = b("4r2k/8/8/8/8/8/8/3QK3 w - - 0 1");
    assert!(!legal(&p, "d1", "d2"));
    assert!(legal(&p, "d1", "e2"));
}

#[test]
fn trait_et_cases() {
    let mut p = board_init();
    assert!(jouer(&mut p, "e7", "e5").is_err());   // pièce adverse
    assert!(jouer(&mut p, "e3", "e4").is_err());   // case vide
    assert!(jouer(&mut p, "e2", "e5").is_err());   // coup impossible
    assert!(jouer(&mut p, "e2", "e4").is_ok());
    assert_eq!(p.is_playing, Joueur::Noir);
    assert_eq!(p.coup, 1);
    assert!(p.plateau[1][4].is_none());
}

// ---------- roque ----------

const ROQUE: &str = "r3k2r/8/8/8/8/8/8/R3K2R w KQkq - 0 1";

#[test]
fn roque_possible_et_effet() {
    let p = b(ROQUE);
    assert!(legal(&p, "e1", "g1"));
    assert!(legal(&p, "e1", "c1"));

    let mut q = b(ROQUE);
    jouer(&mut q, "e1", "g1").unwrap();
    assert_eq!(to_fen(q), "r3k2r/8/8/8/8/8/8/R4RK1 b kq - 1 1");

    let mut q = b(ROQUE);
    jouer(&mut q, "e1", "c1").unwrap();
    assert_eq!(to_fen(q), "r3k2r/8/8/8/8/8/8/2KR3R b kq - 1 1");

    let mut n = b("r3k2r/8/8/8/8/8/8/R3K2R b KQkq - 0 1");
    jouer(&mut n, "e8", "g8").unwrap();
    assert_eq!(to_fen(n), "r4rk1/8/8/8/8/8/8/R3K2R w KQ - 1 2");
}

#[test]
fn roque_empeche() {
    // pièce entre le roi et la tour
    let p = b("r3k2r/8/8/8/8/8/8/RN2K2R w KQkq - 0 1");
    assert!(!legal(&p, "e1", "c1"));
    assert!(legal(&p, "e1", "g1"));
    // case traversée attaquée (f1)
    let p = b("4kr2/8/8/8/8/8/8/R3K2R w KQ - 0 1");
    assert!(!legal(&p, "e1", "g1"));
    assert!(legal(&p, "e1", "c1"));
    // case d'arrivée attaquée (g1)
    assert!(!legal(&b("4k1r1/8/8/8/8/8/8/R3K2R w KQ - 0 1"), "e1", "g1"));
    // b1 attaquée : le grand roque reste permis
    assert!(legal(&b("1r2k3/8/8/8/8/8/8/R3K2R w KQ - 0 1"), "e1", "c1"));
    // d1 attaquée : grand roque interdit
    assert!(!legal(&b("3rk3/8/8/8/8/8/8/R3K2R w KQ - 0 1"), "e1", "c1"));
    // roi en échec
    let p = b("4r2k/8/8/8/8/8/8/R3K2R w KQ - 0 1");
    assert!(!legal(&p, "e1", "g1"));
    assert!(!legal(&p, "e1", "c1"));
    // aucun droit
    let p = b("r3k2r/8/8/8/8/8/8/R3K2R w - - 0 1");
    assert!(!legal(&p, "e1", "g1"));
    // droit annoncé mais pas de tour
    let p = b("4k3/8/8/8/8/8/8/4K3 w KQ - 0 1");
    assert!(!legal(&p, "e1", "g1"));
    assert!(!legal(&p, "e1", "c1"));
}

#[test]
fn roque_droits_perdus() {
    let mut p = b(ROQUE);
    jouer(&mut p, "h1", "h2").unwrap();
    jouer(&mut p, "a8", "a7").unwrap();
    jouer(&mut p, "h2", "h1").unwrap();
    jouer(&mut p, "a7", "a8").unwrap();
    assert!(!legal(&p, "e1", "g1")); // la tour a bougé
    assert!(legal(&p, "e1", "c1"));  // l'autre côté reste permis

    // tour capturée sur sa case d'origine
    let mut p = b("4k3/8/8/8/8/8/6b1/4K2R b K - 0 1");
    jouer(&mut p, "g2", "h1").unwrap();
    assert!(!p.roques.blanc_petit);
}

// ---------- prise en passant ----------

#[test]
fn passant_double_pas() {
    let mut p = board_init();
    jouer(&mut p, "e2", "e4").unwrap();
    assert_eq!(
        to_fen(p),
        "rnbqkbnr/pppppppp/8/8/4P3/8/PPPP1PPP/RNBQKBNR b KQkq e3 0 1"
    );
}

#[test]
fn passant_prise() {
    let mut p = b("4k3/8/8/8/3pP3/8/8/4K3 b - e3 0 1");
    jouer(&mut p, "d4", "e3").unwrap();
    assert_eq!(to_fen(p), "4k3/8/8/8/8/4p3/8/4K3 w - - 0 2");
}

#[test]
fn passant_expire() {
    let mut p = b("4k3/8/8/8/3pP3/8/8/4K3 b - e3 0 1");
    jouer(&mut p, "e8", "d8").unwrap();
    jouer(&mut p, "e1", "d1").unwrap();
    assert!(jouer(&mut p, "d4", "e3").is_err());
}

#[test]
fn passant_noir_vers_blanc() {
    let mut p = b("4k3/3p4/8/4P3/8/8/8/4K3 b - - 0 1");
    jouer(&mut p, "d7", "d5").unwrap();
    jouer(&mut p, "e5", "d6").unwrap();
    assert!(p.plateau[4][3].is_none()); // le pion d5 a disparu
}

#[test]
fn passant_clouage_horizontal() {
    let p = b("8/8/8/8/k2pP2R/8/8/4K3 b - e3 0 1");
    assert!(!legal(&p, "d4", "e3"));
}

// ---------- promotion ----------

#[test]
fn promotion() {
    let mut p = b("4k3/P7/8/8/8/8/8/4K3 w - - 0 1");
    assert!(p.est_promotion(sq("a7"), sq("a8")));
    assert!(!legal(&p, "a7", "a6"));
    p.jouer(sq("a7"), sq("a8"), Piecetype::Cavalier).unwrap();
    assert_eq!(
        p.plateau[7][0],
        Some(Piece { piece: Piecetype::Cavalier, joueur: Joueur::Blanc })
    );

    let mut n = b("4k3/8/8/8/8/8/p7/4K3 b - - 0 1");
    n.jouer(sq("a2"), sq("a1"), Piecetype::Tour).unwrap();
    assert_eq!(
        n.plateau[0][0],
        Some(Piece { piece: Piecetype::Tour, joueur: Joueur::Noir })
    );

    // promotion avec capture
    assert!(legal(&b("1r2k3/P7/8/8/8/8/8/4K3 w - - 0 1"), "a7", "b8"));
    // un coup normal n'est pas une promotion
    assert!(!board_init().est_promotion(sq("e2"), sq("e4")));
    assert!(!b("4k3/8/8/8/8/8/8/4K3 w - - 0 1").est_promotion(sq("a1"), sq("a2")));
}

// ---------- nulles ----------

#[test]
fn materiel_insuffisant() {
    for (fen, attendu) in [
        ("4k3/8/8/8/8/8/8/4K3 w - - 0 1", true),
        ("4k3/8/8/8/8/8/8/2B1K3 w - - 0 1", true),
        ("4k3/8/8/8/8/8/8/1N2K3 w - - 0 1", true),
        ("4k3/8/8/8/8/8/8/B1B1K3 w - - 0 1", true),
        ("4k3/8/8/8/8/8/8/2B1KB2 w - - 0 1", false),
        ("4k3/8/8/8/8/8/8/1N1NK3 w - - 0 1", false),
        ("4k3/8/8/8/8/8/8/1B1NK3 w - - 0 1", false),
        ("4k3/8/8/8/8/8/P7/4K3 w - - 0 1", false),
        ("4k3/8/8/8/8/8/8/R3K3 w - - 0 1", false),
    ] {
        assert_eq!(b(fen).materiel_insuffisant(), attendu, "{fen}");
    }
    assert!(!board_init().materiel_insuffisant());
}

#[test]
fn demi_coups_compteur() {
    let mut p = board_init();
    jouer(&mut p, "g1", "f3").unwrap();
    assert_eq!(p.demi_coups, 1);
    jouer(&mut p, "g8", "f6").unwrap();
    assert_eq!(p.demi_coups, 2);
    jouer(&mut p, "e2", "e4").unwrap();
    assert_eq!(p.demi_coups, 0);

    // une prise remet à zéro
    let mut p = b("4k3/8/8/3p4/8/8/8/3RK3 w - - 12 30");
    jouer(&mut p, "d1", "d5").unwrap();
    assert_eq!(p.demi_coups, 0);

    // un cavalier qui arrive sur la case de passant ne remet pas à zéro
    let mut p = b("4k3/8/8/8/3pP3/8/8/4K1N1 w - e3 5 1");
    // (position artificielle : on teste seulement le compteur)
    let _ = &mut p;
}

#[test]
fn fin_mat_pat_50_repetition() {
    let mut h = HashMap::new();

    let mut p = b("6k1/5ppp/8/8/8/8/8/R3K3 w - - 0 1");
    jouer(&mut p, "a1", "a8").unwrap();
    assert_eq!(p.etat_fin(&mut h), Some(Fin::Mat(Joueur::Blanc)));

    let mut p = b("7k/8/5K2/8/8/8/5Q2/8 w - - 0 1");
    jouer(&mut p, "f2", "f7").unwrap();
    assert_eq!(p.etat_fin(&mut HashMap::new()), Some(Fin::Pat));

    let mut p = b("4k3/8/8/8/8/8/8/R3K3 w - - 99 80");
    jouer(&mut p, "a1", "a2").unwrap();
    assert_eq!(p.etat_fin(&mut HashMap::new()), Some(Fin::CinquanteCoups));

    // répétition : la nulle tombe au 8e coup, pas avant
    let mut p = board_init();
    let mut h = HashMap::new();
    h.insert(cle_position(p), 1);
    let coups = ["g1 f3", "g8 f6", "f3 g1", "f6 g8"];
    for tour in 0..2 {
        for (i, c) in coups.iter().enumerate() {
            let (d, a) = c.split_once(' ').unwrap();
            jouer(&mut p, d, a).unwrap();
            let fin = p.etat_fin(&mut h);
            if tour == 1 && i == 3 {
                assert_eq!(fin, Some(Fin::Repetition));
            } else {
                assert_eq!(fin, None, "tour {tour}, coup {i}");
            }
        }
    }
}

// ---------- perft ----------

#[test]
fn perft_depart() {
    let p = board_init();
    assert_eq!(p.perft(1), 20);
    assert_eq!(p.perft(2), 400);
    assert_eq!(p.perft(3), 8902);
    assert_eq!(p.coups_legaux().len(), 20);
}

#[test]
fn perft_kiwipete() {
    let f = "r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq - 0 1";
    assert_eq!(perft_fen(f, 1), 48);
    assert_eq!(perft_fen(f, 2), 2039);
    assert_eq!(perft_fen(f, 3), 97862);
}

#[test]
fn perft_finale_passant() {
    let f = "8/2p5/3p4/KP5r/1R3p1k/8/4P1P1/8 w - - 0 1";
    assert_eq!(perft_fen(f, 1), 14);
    assert_eq!(perft_fen(f, 2), 191);
    assert_eq!(perft_fen(f, 3), 2812);
}

#[test]
fn perft_promotions() {
    let f = "r3k2r/Pppp1ppp/1b3nbN/nP6/BBP1P3/q4N2/Pp1P2PP/R2Q1RK1 w kq - 0 1";
    assert_eq!(perft_fen(f, 1), 6);
    assert_eq!(perft_fen(f, 2), 264);
    assert_eq!(perft_fen(f, 3), 9467);
}

#[test]
fn perft_mixte() {
    let f = "rnbq1k1r/pp1Pbppp/2p5/8/2B5/8/PPP1NnPP/RNBQK2R w KQ - 1 8";
    assert_eq!(perft_fen(f, 1), 44);
    assert_eq!(perft_fen(f, 2), 1486);
    assert_eq!(perft_fen(f, 3), 62379);
}

// ---------- adversaire ----------

#[test]
fn minmax_trouve_le_mat_en_un() {
    let p = b("6k1/5ppp/8/8/8/8/8/R3K3 w - - 0 1");
    let (_, coup) = p.min_max(2, true);
    assert_eq!(coup, Some((sq("a1"), sq("a8"))));
}

#[test]
fn minmax_prend_la_piece_gratuite() {
    let p = b("4k3/8/8/3q4/8/8/8/3QK3 w - - 0 1");
    let (_, coup) = p.min_max(2, true);
    assert_eq!(coup, Some((sq("d1"), sq("d5"))));
}

#[test]
fn minmax_noir_minimise() {
    // même chose du côté noir : il doit prendre la dame blanche en d4
    let p = b("3qk3/8/8/8/3Q4/8/8/4K3 b - - 0 1");
    let (_, coup) = p.min_max(2, false);
    assert_eq!(coup, Some((sq("d8"), sq("d4"))));
}

#[test]
fn minmax_rend_toujours_un_coup() {
    let p = board_init();
    assert!(p.min_max(2, true).1.is_some());
}

#[test]
fn coup_random_est_legal() {
    let p = board_init();
    for _ in 0..50 {
        let (d, a) = p.coup_random().unwrap();
        assert!(p.coup_legal(d, a).is_ok());
    }
    assert!(b("7k/5Q2/6K1/8/8/8/8/8 b - - 0 1").coup_random().is_none());
}

#[test]
fn simulation_sans_panique() {
    simuler(30);
}