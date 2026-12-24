use crate::affichage::{symbole};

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
    if !champs.len() == 6 {return Err("Le format du FEN n'est pas respectée, pas le bon schéma en 6 blocs")}

    let rangs : Vec<&str> = champs[0].split('/').collect() ;
    if !rangs.len() == 8 { return Err("Le format du FEN n'est pas respectée, pas le bon nombre de lignes")}
    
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
                if !ch.is_alphabetic() { return Err("Le format du FEN n'est pas respectée, mauvais type de charactère dans le bloc 1")} 
                
                let mut p = Piece {  piece : Piecetype::Pion , joueur : Joueur::Blanc } ;
                
                if ch.is_ascii_lowercase() {
                    p.joueur = Joueur::Noir ;
                }
                
                let Ok(pt)= car_to_piece(ch) else {return Err("Le format du FEN n'est pas respectée, pièce inconnue")};
                    p.piece = pt ;
                    if c >7 {return Err("Le format du FEN n'est pas respectée, trop de pièce sur une même ligne")}
                    plateau[l][c] = Some(p);
                    c += 1;
            }
        }
        if c!= 8 {
                return Err("Le format du FEN n'est pas respectée, ligne incomplète")
        }
    }
    match champs[1] {
        "w" => {
            let Ok(m) = champs[5].parse::<i32>() else { return Err("Le format du FEN n'est pas respectée, nombre de coups mal noté")} ;
                
                if m <= 0 { return Err("Le format du FEN n'est pas respectée, nombre de coup négatif ou nul")}
                let m = 2*(m-1) ;
                let board = Board {coup : m, is_playing : Joueur::Blanc, plateau: plateau } ;
                Ok(board)

        },

        "b" => {
            let Ok(m) = champs[5].parse::<i32>() else { return Err("Le format du FEN n'est pas respectée, nombre de coup négatif ou nul")};
            
            if m<=0 {return Err("Le format du FEN n'est pas respectée, nombre de coup négatif ou nul")}
                
                let m = 2*(m-1)+1 ;
                let board = Board {coup : m, is_playing : Joueur::Noir, plateau: plateau } ;
                Ok(board)
        },

        _ => Err("Le format du FEN n'est pas respectée, couleurs du joueur à jouer mal notée")
    }
}

pub fn to_fen(board : Board) -> String {
    let mut fen = String::new() ;
    for i in 0..8 {
        let l = 7-i ;
        let mut vides = 0 ;
        for c in 0..8{
            let ch = symbole(board.plateau[l][c]) ;
            if ch =='.' {
                vides += 1
            }
            else {
                if vides >0 {
                    fen.push_str(&vides.to_string()) ;
                    vides = 0 ;
                }
                fen.push(ch) ; 
            }
        }
        if vides >0 {
                fen.push_str(&vides.to_string()) ;
            }
        if i<7 {
            fen.push('/') ;
        }
    }

    fen.push_str(" ");

    if board.is_playing == Joueur::Blanc {
        fen.push('w')
    }
    else {
        fen.push('b') 
    }

    fen.push_str(" - - - "); //futur roques, en passant et demi coup pour nul

    fen.push_str(&(board.coup/2+1).to_string());

    fen 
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
    Board { coup : 1 ,is_playing : Joueur::Blanc, plateau}
} 


impl Board {

    pub fn deplacement(&mut self, depart :(usize,usize),arrivee:(usize,usize), promotion : Piecetype) {
        let piece = self.plateau[depart.0][depart.1] ;
        self.plateau[depart.0][depart.1] = None ;
        self.plateau[arrivee.0][arrivee.1] = piece ;
        if let Some(p) = self.plateau[arrivee.0][arrivee.1] {
            if p.piece == Piecetype::Pion {
                match (arrivee.0,p.joueur) {
            (7,Joueur::Blanc) => self.plateau[arrivee.0][arrivee.1] = Some(Piece {piece : promotion , joueur : Joueur::Blanc}),
            (0,Joueur::Noir) => self.plateau[arrivee.0][arrivee.1] = Some(Piece {piece : promotion , joueur : Joueur::Noir}),
            _ => {}
        }
            }
        }
    }

    pub fn est_promotion(&self,dep  :(usize,usize),arr : (usize,usize)) -> bool {
        if let Some(p) = self.plateau[dep.0][dep.1] {
            if p.piece == Piecetype::Pion {
                match (arr.0,p.joueur) {
            (7,Joueur::Blanc) => true,
            (0,Joueur::Noir) => true,
            _ => false
                }
            }
            else {false }
        }
        else { false }
    } 

    pub fn jouer(&mut self, dep  :(usize,usize), arr : (usize,usize), promotion : Piecetype) -> Result<(), &'static str> {

        match self.coup_legal(dep, arr) {
            Err(msg) => return Err(msg),
            Ok(()) => {
                self.deplacement(dep, arr, promotion);
                self.is_playing = anti_j(self.is_playing) ;
                self.coup += 1;
                Ok(())
            }
        }  
    }

    pub fn coup_legal(&self, dep  :(usize,usize), arr : (usize,usize)) -> Result<(), &'static str> {

        let (l,c) = (dep.0 as i32, dep.1 as i32);
        let (i,j) = (arr.0 as i32, arr.1 as i32);

        if !est_dans_plateau((l,c)) || !est_dans_plateau((i,j)) {return Err("Les coups joués doivent être dans le plateau")}
        // on vérifie que les coups sont dans le plateau

        let Some(p) = self.plateau[dep.0][dep.1] else {return Err("Il n'y a pas de pièce jouable ici") } ;
        // on vérifie qu'on joue bien une pièce 

        if p.joueur != self.is_playing {return Err("Vous ne pouvez pas jouer une pièce de l'adversaire !")}
        //on vérifie le joueur 

        if !self.coups_possibles(dep)[arr.0][arr.1] {return Err("Ce coup là n'est pas légal !") }
        //on vérifie la faisabilité du coup

        let mut copie= *self; 
        copie.deplacement(dep, arr, Piecetype::Dame) ;

        if copie.est_en_echec(p.joueur) {return Err("Le roi se trouverait en échec !")}
        // on vérifie que le roi n'est pas en échec

        Ok(())
    }

    pub fn a_coup_legal(&self) -> bool {
        for l in 0..8 {
            for c in 0..8 {
                
                if let Some(p) = self.plateau[l][c] {                
                    if p.joueur == self.is_playing {
                        let coup = self.coups_possibles((l,c)) ;

                        for i in 0..8 {
                            for j in 0..8 {
                                
                                if coup[i][j] && self.coup_legal((l,c), (i,j)).is_ok() {
                                    return true
                                }
                            }
                        }
                    
                    }
                }
            }
        }
        false 
    } 

    pub fn trouver_roi(&self, joueur : Joueur) -> Result<(usize,usize), &'static str> {
        for l in 0..8 {
            for c in 0..8 {
                match self.plateau[l as usize][c as usize] {
                    None => {}
                    Some(p ) if p.piece == Piecetype::Roi && p.joueur == joueur => return Ok((l as usize,c as usize)),
                    Some(_) => {}
                }
            }
        }
        Err("Il n'y a pas de roi de cette couleur sur ce plateau, cette partie est déja finie ou plus valide")
    }

    pub fn est_en_echec(&self, joueur : Joueur) -> bool {
        let Ok(roi) = self.trouver_roi(joueur) else { return false} ;
        for l in 0..8 {
            for c in 0..8 {
                if let Some(p)= self.plateau[l][c] {
                    if p.joueur == anti_j(joueur) && self.coups_possibles((l,c))[roi.0][roi.1] {
                        return true 
                    }
                }
            }
        }
    false 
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