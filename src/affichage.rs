use crate::board::{Board, Joueur::*, Piece, Piecetype::*};


pub fn symbole(case : Option<Piece>) -> char {
    match case {
        None => '.',
        Some(p) => {
            match p.joueur {
                Blanc => {
                    match p.piece {
                        Roi => 'K',
                        Dame => 'Q',
                        Tour => 'R',
                        Pion => 'P',
                        Cavalier => 'N',
                        Fou => 'B'
                    }
                }
                Noir => {
                    match p.piece {
                        Roi => 'k',
                        Dame => 'q',
                        Tour => 'r',
                        Pion => 'p',
                        Cavalier => 'n',
                        Fou => 'b'
                    }
                }
            }
        }
    }
}

impl Board {

    pub fn affichage(&self) {
        for i in 0..8 {
            let l = 7-i ;
            print!("{}", l+1);
            print!("  ");
            for c in 0..8 {
                print!("{}", symbole(self.plateau[l][c]));
                print!(" ");
            }
            println!("  ");
        }
        println!("   a b c d e f g h  ");
    }

}
