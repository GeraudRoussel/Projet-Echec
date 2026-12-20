use crate::board;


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
pub fn car_to_piece(ch : char) -> Result<Piecetype, &'static str>  {
    let c = ch.to_ascii_lowercase() ;
    match c {
        'k'=> Ok(Piecetype::Roi),
        'q' => Ok(Piecetype::Dame),
        'p' => Ok(Piecetype::Pion),
        'n' => Ok(Piecetype::Cavalier),
        'b' => Ok(Piecetype::Fou),
        'r' => Ok(Piecetype::Tour),
        _ => Err("Ce n'est pas  une piece")
    }
}




pub fn from_fen(fen : &str) -> Result<Board, &'static str> {
  let champs : Vec<&str> = fen.split_whitespace().collect() ;
    if champs.len() == 6 {
        let rangs : Vec<&str> = champs[0].split('/').collect() ;
        if rangs.len() == 8 {
            let mut plateau: [[Option<Piece>; 8]; 8] = [[None;8];8] ;
            for (i,ligne) in rangs.iter().enumerate() {
                let l : usize = 7-i ;
                let mut c:usize = 0 ;
                for ch in ligne.chars() {
                    if let Some(n)=ch.to_digit(10) {
                        let n= n as usize;
                        if c+n>8 { return Err("Trop de pièce sur une même ligne")}
                        c += n ;
                    }
                    else {
                        if ch.is_alphabetic() {
                            let mut p = Piece {  piece : Piecetype::Pion , joueur : Joueur::Blanc } ;
                            if ch.is_ascii_lowercase() {
                                p.joueur = Joueur::Noir ;
                            }
                            if let Ok(pt)= car_to_piece(ch) {
                                p.piece = pt ;
                                if c >7 {return Err("Le format du FEN n'est pas respectée, trop de pièce sur une même ligne")}
                                plateau[l][c] = Some(p);
                                c += 1;
                            } 
                            else {
                                return Err("Le format du FEN n'est pas respectée, pièce inconnue")
                            }
                        }
                        else {
                            return Err("Le format du FEN n'est pas respectée, mauvais type de charactère dans le bloc 1")
                        }
                    }
                }
                if c!= 8 {
                        return Err("Le format du FEN n'est pas respectée, ligne incomplète")
                }
            }
            match champs[1] {
                "w" => {
                    if let Ok(m) = champs[5].parse::<i32>() {
                        if m>0 {
                        let board = Board {coup : m, is_playing : Joueur::Blanc, plateau: plateau } ;
                        Ok(board)
                        } 
                        else {
                            Err("Le format du FEN n'est pas respectée, nombre de coup négatif ou nul")
                        }
                    } 
                    else {
                        Err("Le format du FEN n'est pas respectée, nombre de coups mal noté")
                    }
                },
                "b" => {if let Ok(m) = champs[5].parse::<i32>()  {
                    if m>0 {
                        let board = Board {coup : m, is_playing : Joueur::Noir, plateau: plateau } ;
                        Ok(board)
                        }
                    else {
                        Err("Le format du FEN n'est pas respectée, nombre de coup négatif ou nul")
                    } 
                    } 
                    else {
                        Err("Le format du FEN n'est pas respectée, nombre de coups mal noté")
                    }
                },
                _ => Err("Le format du FEN n'est pas respectée, couleurs du joueur à jouer mal notée")
            }
        }
        else {
            Err("Le format du FEN n'est pas respectée, pas le bon nombre de lignes")
        }
    }
    else {
        return Err("Le format du FEN n'est pas respectée, pas le bon schéma en 6 blocs")
    }
}

//pub fn to_fen(board : Board) -> &str {}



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
    Board { coup : 1 ,is_playing : Joueur::Blanc, plateau}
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