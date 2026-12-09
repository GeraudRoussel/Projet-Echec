#[derive(Debug,Clone,Copy,PartialEq)]
pub enum Joueur {
    Blanc,
    Noir
}
#[derive(Debug,Clone,Copy,PartialEq)]
pub enum Piece {
    Roi {joueur: Joueur , can_roque : bool},
    Dame {joueur: Joueur},
    Fou {joueur: Joueur}, 
    Cavalier {joueur: Joueur},
    Tour {joueur: Joueur}, 
    Pion {joueur: Joueur}, 
}
#[derive(Debug,Clone,Copy,PartialEq)]
pub struct Board {
    coup : i32,
    plateau : [[Option<Piece>;8];8],

}


pub fn board_init() -> Board {

    let mut plateau = [[None;8];8];
    for i in 0..8 {
        plateau[1][i]=Some(Piece::Pion {Joueur::Blanc}) ;
        plateau[6][i]=Some(Piece::Pion {Joueur::Noir} ) ;
    }
    plateau[0][0]=Some(Piece::Tour {Joueur::Blanc});
    plateau[0][7]=Some(Piece::Tour {Joueur::Blanc});
    plateau[7][0]=Some(Piece::Tour {Joueur::Noir}) ;
    plateau[7][7]=Some(Piece::Tour {Joueur::Noir}) ;
    plateau[0][1]= Some(Piece::Cavalier {Joueur::Blanc} );
    plateau[0][6]=Some(Piece::Cavalier {Joueur::Blanc} );
    plateau[7][1]=Some(Piece::Cavalier {Joueur::Noir} );
    plateau[7][6]=Some(Piece::Cavalier {Joueur::Noir} );
    plateau[0][2]= Some (Piece::Fou {Joueur::Blanc});
    plateau[0][5]= Some (Piece::Fou {Joueur::Blanc});
    plateau[7][2]= Some(Piece::Fou {Joueur::Noir});
    plateau[7][5]= Some(Piece::Fou {Joueur::Noir});
    plateau[0][3]= Some (Piece::Dame {Joueur::Blanc}); 
    plateau[0][4]= Some(Piece::Roi {Joueur::Blanc});
    plateau[7][3]= Some (Piece::Dame {Joueur::Noir});
    plateau[7][4]= Some(Piece::Roi {Joueur::Noir});
    Board {0 , plateau}
} 


impl Board {
    fn deplacement(depart :(usize,usize),arrivee:(usize,usize),&mut self)-> Board {
        
    }

}
