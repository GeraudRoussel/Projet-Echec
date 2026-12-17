
mod board ;
mod affichage;
mod movement;

use board::{fen_create, Piecetype};


fn main() {
    let b = fen_create("4k3/8/8/8/8/8/4P3/4K3 w - - 0 1").unwrap();
assert_eq!(b.plateau[1][4].unwrap().piece, Piecetype::Pion);
}

