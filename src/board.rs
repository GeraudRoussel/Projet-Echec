 

#[derive(Debug,Clone,Copy,PartialEq)]
pub enum Joueur {
    Blanc,
    Noir
}
#[derive(Debug,Clone,Copy,PartialEq)]
pub enum Piecetype {
    Roi,
    Dame,
    Fou, 
    Cavalier ,
    Tour , 
    Pion, 
}
#[derive(Debug,Clone,Copy,PartialEq)]
pub struct Piece {
    pub piece : Piecetype,
    pub joueur : Joueur 
}

#[derive(Debug,Clone,Copy,PartialEq)]
pub struct Board {
    pub coup : i32,
    pub is_playing : Joueur,
    pub plateau : [[Option<Piece>;8];8],

}
pub fn anti_j(joueur : Joueur)-> Joueur {
    if joueur== Joueur::Blanc {
        Joueur::Noir
    }
    else {
        Joueur::Blanc
    }
}

pub fn board_init() -> Board {

    let mut plateau = [[None;8];8];
    for i in 0..8 {
        plateau[1][i]=Some(Piece {piece :Piecetype::Pion, joueur : Joueur::Blanc}) ;
        plateau[6][i]=Some(Piece {piece :Piecetype::Pion, joueur : Joueur::Noir } ) ;
    }
    plateau[0][0]=Some(Piece {piece :Piecetype::Tour, joueur : Joueur::Blanc});
    plateau[0][7]=Some(Piece {piece :Piecetype::Tour, joueur : Joueur::Blanc});
    plateau[7][0]=Some(Piece {piece :Piecetype::Tour, joueur : Joueur::Noir} ) ;
    plateau[7][7]=Some(Piece {piece :Piecetype::Tour, joueur : Joueur::Noir }) ;
    plateau[0][1]= Some(Piece {piece :Piecetype::Cavalier, joueur : Joueur::Blanc} );
    plateau[0][6]=Some(Piece {piece :Piecetype::Cavalier  , joueur : Joueur::Blanc});
    plateau[7][1]=Some(Piece {piece :Piecetype::Cavalier , joueur : Joueur::Noir });
    plateau[7][6]=Some(Piece {piece :Piecetype::Cavalier,  joueur : Joueur::Noir });
    plateau[0][2]= Some (Piece {piece :Piecetype::Fou, joueur : Joueur::Blanc});
    plateau[0][5]= Some (Piece {piece : Piecetype::Fou,joueur: Joueur::Blanc} );
    plateau[7][2]= Some(Piece {piece :Piecetype::Fou , joueur : Joueur::Noir});
    plateau[7][5]= Some(Piece {piece :Piecetype::Fou , joueur : Joueur::Noir});
    plateau[0][3]= Some (Piece {piece:Piecetype::Dame,joueur: Joueur::Blanc} ); 
    plateau[0][4]= Some(Piece {piece :Piecetype::Roi , joueur : Joueur::Blanc});
    plateau[7][3]= Some (Piece {piece :Piecetype::Dame, joueur : Joueur::Noir} );
    plateau[7][4]= Some(Piece {piece :Piecetype::Roi, joueur : Joueur::Noir});
    Board { coup : 0 ,is_playing : Joueur::Blanc, plateau}
} 


impl Board {
    pub fn deplacement(&mut self, depart :(usize,usize),arrivee:(usize,usize)) {
        let piece = self.plateau[depart.0][depart.1] ;
        self.plateau[depart.0][depart.1] = None ;
        self.plateau[arrivee.0][arrivee.1] = piece ;
    }

    pub fn jouer(&mut self, dep  :(usize,usize), arr : (usize,usize)) -> Result<(), &'static str> {
        
        let (l,c) = (dep.0 as i32, dep.1 as i32);
        let (i,j) = (arr.0 as i32, arr.1 as i32);

        if est_dans_plateau((l,c)) && est_dans_plateau((i,j)) {// on vérifie que les coups sont dans le plateau

            if let Some(p) = self.plateau[dep.0][dep.1] { // on vérifie qu'on joue bien une pièce 

                if p.joueur == self.is_playing { //on vérifie le joueur 

                    if self.coups_possibles(dep)[arr.0][arr.1] { //on vérifie la faisabilité du coup
                        self.deplacement(dep, arr) ;
                        self.is_playing = anti_j(self.is_playing) ;
                        self.coup += 1;
                        Ok(())                    
                    }
                    else {
                        Err("Ce coup là n'est pas légal !")
                    }
                }
                else {
                    Err("Vous ne pouvez pas jouer une pièce de l'adversaire !")
                }}
            else {
            Err("Il n'y a pas de pièce jouable ici")
            }
        }
        else {
            Err("Les coups joués doivent être dans le plateau")
        }        
    }


}

pub fn est_dans_plateau((l,c):(i32,i32)) -> bool {
    (0..8).contains(&l) && (0..8).contains(&c)
}

pub fn somme_plateau_bool(tab:[[bool;8];8]) -> i32 {
    let mut compteur = 0;
    for i in 0..8 {
        for j in 0..8 {
            if tab[i as usize][j as usize]==true {
                compteur = compteur+1
            }
        }
    }
    compteur
}