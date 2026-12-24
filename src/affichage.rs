use crate::board::{Board, Joueur::*, Piece, Piecetype::*};


pub fn symbole(case : Option<Piece>) -> char {
    let Some(p) = case else { return '.'} ;
    let ch = match p.piece {
                Roi => 'k',
                Dame => 'q',
                Pion => 'p',
                Fou => 'b',
                Cavalier => 'n',
                Tour =>  'r'
            } ;
            if p.joueur == Blanc {
                ch.to_ascii_uppercase()
            }
            else {
                ch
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

