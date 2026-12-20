
mod board ;
mod affichage;
mod movement;

use crate::board::{Joueur, from_fen};


fn main() {
    let b = from_fen("r1bqk2r/ppp2ppp/2n1pn2/2bp4/2B1P3/2NP1N2/PPP2PPP/R1BQK2R w KQkq - 4 5").unwrap();
b.compte_coup_possible(Joueur::Blanc)
}

