use std::collections::HashMap;

use crate::{affichage::symbole, interface::{couple_to_str, str_to_couple}};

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

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Roques {
    pub blanc_petit: bool,
    pub blanc_grand: bool,
    pub noir_petit: bool,
    pub noir_grand: bool,
}

#[derive(Debug,Clone,Copy,PartialEq)]
pub enum Fin {
    Mat(Joueur),
    Pat, 
    Materiel,
    Repetition,
    CinquanteCoups 
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Piece {
    pub piece : Piecetype,
    pub joueur : Joueur 
}

#[derive(Debug,Clone,Copy,PartialEq)]
pub struct Board {
    pub coup : i32,
    pub is_playing : Joueur,
    pub plateau : [[Option<Piece>;8];8],
    pub roques : Roques ,
    pub en_passant : Option<(usize,usize)>,
    pub demi_coups : i32

}



pub fn roques_init(b: bool) -> Roques {
    Roques { blanc_petit: b, blanc_grand: b, noir_petit: b, noir_grand: b }
}


pub fn anti_j(joueur : Joueur)-> Joueur {

    if joueur== Joueur::Blanc { return Joueur::Noir}
    
    Joueur::Blanc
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
         _  => Err("Ce n'est pas  une piece")
    
    }
}

pub fn cle_position(b:Board)-> String {

    to_fen(b).split_whitespace().take(4).collect::<Vec<&str>>().join(" ")

}

pub fn from_fen(fen : &str) -> Result<Board, &'static str> {

    let mut board = Board { coup: 1, is_playing: Joueur::Blanc, plateau: [[None;8];8], roques: roques_init(false), en_passant : None, demi_coups:0 } ;

    let champs : Vec<&str> = fen.split_whitespace().collect() ;
    if champs.len() != 6 {return Err("Le format du FEN n'est pas respectée, pas le bon schéma en 6 blocs")}

    let rangs : Vec<&str> = champs[0].split('/').collect() ;
    if rangs.len() != 8 { return Err("Le format du FEN n'est pas respectée, pas le bon nombre de lignes")}
    
    let mut plateau: [[Option<Piece>; 8]; 8] = [[None;8];8] ;
    for (i,ligne) in rangs.iter().enumerate() {
        
        let l : usize = 7-i ;
        let mut c:usize = 0 ;

        for ch in ligne.chars() { // on identifie le type de caractère et remplissons le plateau en fonction

            if let Some(n)=ch.to_digit(10) {
                let n= n as usize;
                if c+n>8 { return Err("Trop de pièce sur une même ligne")}
                c += n ;
            }
            else {
                if !ch.is_alphabetic() { return Err("Le format du FEN n'est pas respectée, mauvais type de charactère dans le bloc 1")} 
                
                let mut p = Piece {  piece : Piecetype::Pion , joueur : Joueur::Blanc } ;
                
                if ch.is_ascii_lowercase() { p.joueur = Joueur::Noir }
                
                let Ok(pt)= car_to_piece(ch) else {return Err("Le format du FEN n'est pas respectée, pièce inconnue")};
                
                if c >7 {return Err("Le format du FEN n'est pas respectée, trop de pièce sur une même ligne")}
                
                p.piece = pt ;
                plateau[l][c] = Some(p);
                c += 1;

            }
        }

        if c!= 8 { return Err("Le format du FEN n'est pas respectée, ligne incomplète") }

    }

    board.plateau = plateau ;

    match champs[1] {// on regarde quel est le joueur en train de jouer 

        "w" => {

            let Ok(m) = champs[5].parse::<i32>() else { return Err("Le format du FEN n'est pas respectée, nombre de coups mal noté")} ;
                
                if m <= 0 { return Err("Le format du FEN n'est pas respectée, nombre de coup négatif ou nul")}
                
                let m = 2*(m-1) ;
                board.coup = m ;
                board.is_playing = Joueur::Blanc ;

        },

        "b" => {

            let Ok(m) = champs[5].parse::<i32>() else { return Err("Le format du FEN n'est pas respectée, nombre de coups mal noté")} ;
            if m<=0 {return Err("Le format du FEN n'est pas respectée, nombre de coup négatif ou nul")}
                
            let m = 2*(m-1)+1 ;
            board.coup = m ;
            board.is_playing = Joueur::Noir ;

        },

         _ => return Err("Le format du FEN n'est pas respectée, couleurs du joueur à jouer mal notée")
    
    }
    
    if champs[2] != "-" { // on regarde les roques

        for ch in champs[2].chars() {
             
            match ch {

                'Q' => board.roques.blanc_grand = true,
                'K' => board.roques.blanc_petit =true,
                'q' => board.roques.noir_grand = true,
                'k' => board.roques.noir_petit = true,
                 _  => return Err("Le format du FEN n'est pas respectée, les roques sont mals notés ")
            
            }

        }
    }

    if champs[3]!= "-" {//on regarde les en passant

        let Some(en_passant_possible)  = str_to_couple(champs[3]) else {return Err("Le format FEN n'est pas respecté, l'en passant est mal noté")} ;
        
        if board.is_playing == Joueur::Blanc && en_passant_possible.0 !=5 {return Err("Le format FEN n'est pas respecté, on ne peut faire de en passant sur cette case voyons !")}

        if board.is_playing == Joueur::Noir && en_passant_possible.0 !=2 {return Err("Le format FEN n'est pas respecté, on ne peut faire de en passant sur cette case voyons !")}


        board.en_passant = Some(en_passant_possible) ;

    }

    

    let Ok(n) = champs[4].parse::<i32>() else { return Err("Le format FEN n'est pas respecté, le nombre de demi coups n'est pas noté correctement")} ;
    //lecture du demi coup
    if n<0 {return Err("Le format FEN n'est pas respecté, le nombre de demi coup est négatif")}
    board.demi_coups = n ;

    Ok(board)

}

pub fn to_fen(board : Board) -> String {
    
    let mut fen = String::new() ;
    
    for i in 0..8 {
    
        let l = 7-i ;
        let mut vides = 0 ;
    
        for c in 0..8{
    
            let ch = symbole(board.plateau[l][c]) ;
    
            if ch =='.' { vides += 1 }

            else {
            
                if vides >0 {
                    fen.push_str(&vides.to_string()) ;
                    vides = 0 ;
            
                }
            
                fen.push(ch) ; 
            
            }
        }
        
        if vides >0 { fen.push_str(&vides.to_string()) } //on rajoute les potentielles cases vides en fin de ligne
        
        if i<7 { fen.push('/') } //  on met un '/' en fin de ligne
    
    }

    fen.push_str(" ");

    if board.is_playing == Joueur::Blanc {
    //On vérifie si le joueur est le blanc

        fen.push('w')
    } //On vérifie si le joueur est le blanc
    
    else {
    //Sinon on met Noir

        fen.push('b') ;
    
    }

    fen.push_str(" ");

    if board.roques != roques_init(false) {

        if board.roques.blanc_petit {fen.push('K')}
        if board.roques.blanc_grand { fen.push('Q');}
        if board.roques.noir_petit { fen.push('k')}
        if board.roques.noir_grand { fen.push('q')}

    }
    else {fen.push('-'); }
    
    fen.push(' ');

    if let Some((l,c)) = board.en_passant {//gestion du en passant
        if let Ok(s) = couple_to_str((l,c)) {
            fen.push_str(&s);
        }
    }
    else {
        fen.push('-');
    }

    fen.push(' ');


    fen.push_str(&board.demi_coups.to_string()); //futur demi coup pour nul

    fen.push(' ');

    fen.push_str(&(board.coup/2+1).to_string());

    fen 
}

pub fn perft_fen(fen: &str, d: u32) -> u64 { from_fen(fen).unwrap().perft(d) }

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
    
    Board { coup : 0 ,is_playing : Joueur::Blanc, plateau, roques : roques_init(true), en_passant : None, demi_coups : 0 }
} 

pub fn est_dans_plateau((l,c):(i32,i32)) -> bool {
    (0..8).contains(&l) && (0..8).contains(&c)
}

impl Board {

    pub fn deplacement(&mut self, depart :(usize,usize),arrivee:(usize,usize), promotion : Piecetype) {
        
        let piece = self.plateau[depart.0][depart.1] ;
        let passant = self.en_passant ;
        self.en_passant = None ;

        if arrivee == (0,0) || depart == (0,0) {self.roques.blanc_grand = false}
        if arrivee == (0,7) || depart == (0,7) {self.roques.blanc_petit = false}
        if arrivee == (7,0) || depart == (7,0) {self.roques.noir_grand = false}
        if arrivee == (7,7) || depart == (7,7) {self.roques.noir_petit = false}


        if let Some(p) = self.plateau[depart.0][depart.1] {//on gère en passant 

            if p.piece == Piecetype::Pion && Some(arrivee) == passant && depart.1 != arrivee.1{// si on capture en passant on déplace le pion et enlève la pièce capturée
                
                self.plateau[depart.0][arrivee.1] = None ; //on supprime le pion capturé
            }

            else {
                
                if p.piece == Piecetype::Pion && depart.0.abs_diff(arrivee.0) == 2 {// si notre coup et un en passant
                
                    self.en_passant = Some(((depart.0+arrivee.0)/2,arrivee.1)) ; // on met à jour le en_passant
                
                }
            }
        }


        
        if let Some(r) = self.plateau[depart.0][depart.1] {// si la pièce bougée est un roi on enlève les roques 

            if r.piece == Piecetype::Roi {

                let l = depart.0;
                
                if depart.1 == 4 && arrivee == (l, 6) {
                    
                    self.plateau[l][5] = self.plateau[l][7];
                    self.plateau[l][7] = None;
                
                }
                
                if depart.1 == 4 && arrivee == (l, 2) {
                    
                    self.plateau[l][3] = self.plateau[l][0];
                    self.plateau[l][0] = None;
                
                }

                match r.joueur {
                    
                    Joueur::Blanc => {self.roques.blanc_grand = false ; self.roques.blanc_petit = false}
                    Joueur::Noir => {self.roques.noir_grand= false ; self.roques.noir_petit = false}

                }
            }
        }



        self.plateau[depart.0][depart.1] = None ;
        self.plateau[arrivee.0][arrivee.1] = piece ;
        

        if let Some(p) = self.plateau[arrivee.0][arrivee.1] {//on gère la promotion 
        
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

                self.demi_coups += 1;

                if let Some(p)=self.plateau[dep.0][dep.1] {

                    if p.piece == Piecetype::Pion {
                        self.demi_coups = 0
                    }
                }

                if self.plateau[arr.0][arr.1].is_some() {
                    self.demi_coups = 0
                }

                self.deplacement(dep, arr, promotion);
                self.is_playing = anti_j(self.is_playing) ;
                self.coup += 1;
                Ok(())
            }
        }  
    }

    pub fn etat_fin(&self, historique : &mut HashMap<String, i32>) -> Option<Fin>{
        
        if !self.a_coup_legal() {
        //On vérifie que l'autre joueur pourra encore jouer

            if self.est_en_echec(self.is_playing) {
            // si l'adversaire ne peut plus jouer et est en échec :c'est finie !
                
                return Some(Fin::Mat(anti_j(self.is_playing)))
            
            }
            
            else {
            // Sinon c'est qu'on est en position NULLE 

                return Some(Fin::Pat)
            
            }
        }

        if self.demi_coups>= 100 {
            
            return Some(Fin::CinquanteCoups)
        }

        if self.materiel_insuffisant() {

            return Some(Fin::Materiel)
            
        }

        let n: &mut i32    = historique.entry(cle_position(*self)).or_insert(0);
        *n +=1 ;
        
        if *n >=3 {
            
            return Some(Fin::Repetition)
        }
        
        None
    }

    pub fn apres_coup(&self, historique :&mut HashMap<String, i32>) -> bool {
        
        if !self.a_coup_legal() {
        //On vérifie que l'autre joueur pourra encore jouer

            if self.est_en_echec(self.is_playing) {
            // si l'adversaire ne peut plus jouer et est en échec :c'est finie !

                self.affichage();
                println!("Échec et mat ! Victoire des {:?}", anti_j(self.is_playing));
            
            }
            
            else {
            // Sinon c'est qu'on est en position NULLE 

                self.affichage();
                println!("Pat : partie nulle.");
            
            }
            
            return true

        }

        if self.demi_coups>= 100 {
            self.affichage();
            println!("Nulle par règle des 50 coups !");
            return true
        }

        if self.materiel_insuffisant() {

            self.affichage();
            println!("Nulle par manque de matériel !") ;
            return true
            
        }

        let n: &mut i32    = historique.entry(cle_position(*self)).or_insert(0);
        *n +=1 ;
        
        if *n >=3 {
            
            self.affichage();
            println!("Nulle par répétition !");
            return true
        }
            false
        }
                
    pub fn verifier_roque(&self, joueur : Joueur, petit : bool) -> Result<(), &'static str> {

        let l = if joueur == Joueur::Blanc {0} else {7};

        let droit = match (joueur,petit) {

            (Joueur::Blanc,true) => self.roques.blanc_petit,
            (Joueur::Blanc, false) => self.roques.blanc_grand,
            (Joueur::Noir,true) => self.roques.noir_petit,
            (Joueur::Noir,false) => self.roques.noir_grand,
        };

        if !droit { return Err("Roque impossible : le roi ou la tour a déjà bougé")}

        let c = if petit {7} else {0} ;
        if self.plateau[l][c] != Some(Piece { piece: Piecetype::Tour, joueur }) { return Err("Roque impossible : la tour ne se trouve pas à la bonne place !")}
        // la tour est-elle vraiment là ?

        if !petit && (self.plateau[l][1] !=None || self.plateau[l][2] != None || self.plateau[l][3] != None ) {return Err("Roque impossible : les cases du grand roque ne sont pas vides !")}
        // les cases entre le roi et la tour sont-elles vides (grand roque)

        if petit && (self.plateau[l][5] !=None || self.plateau[l][6] != None) { return Err("Roque impossible : les cases du petit roque ne sont pas vides")}
        // les cases entre le roi et la tour sont-elles vides (petit roque)

        if self.est_en_echec(joueur) { return Err("Roque impossible : le roi est en échec !")}
        // le roi est-il en échec 

        let c_traverse = if petit {5} else {3} ;
        let mut copie = *self ;

        copie.deplacement((l,4), (l,c_traverse), Piecetype::Dame);
        
        if copie.est_en_echec(joueur) {return Err("La case traversée est attaquée !")}

        Ok(())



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

        let l = if p.joueur == Joueur::Blanc {0} else {7};
        let est_roque = p.piece == Piecetype::Roi && dep == (l,4) && arr.0 == l && (arr.1 == 2 || arr.1 == 6);

        if est_roque {

            self.verifier_roque(p.joueur, arr.1 == 6)?;

        }
        else {
            if !self.coups_possibles(dep)[arr.0][arr.1] {return Err("Ce coup là n'est pas légal !") }
            //on vérifie la faisabilité du coup
        }

        if self.laisse_roi_en_echec(dep, arr, p.joueur) {return Err("Le roi se trouverait en échec !")}
        // on vérifie que le roi n'est pas en échec

        Ok(())
    }

    pub fn coups_legaux(&self) -> Vec<((usize,usize),(usize,usize))> {

        let mut liste: Vec<((usize,usize),(usize,usize))> = Vec::new() ;

        for l in 0..8 {
            for c in 0..8 {

                if let Some(p) = self.plateau[l][c] {
                    if p.joueur == self.is_playing {

                        let tab = self.coups_possibles((l,c)) ;

                        for i in 0..8 {
                            for j in 0..8 {

                                if tab[i][j] && !self.laisse_roi_en_echec((l,c),(i,j), p.joueur) {
                                    liste.push(((l,c),(i,j)))
                                }
                            }
                        }

                        if p.piece == Piecetype::Roi && c == 4 && (l==0 || l==7){ //on ajoute les roques

                            for c_ in [2,6] {

                                if self.coup_legal((l,c), (l,c_)).is_ok() {
                                    
                                    liste.push(((l,c),(l,c_)))
                                }
                            }

                        }
                        
                    }
                }

            }
        }
        liste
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

    pub fn laisse_roi_en_echec(&self, dep  :(usize,usize),arr : (usize,usize),joueur : Joueur) -> bool {
        let mut copie = *self ;
        copie.deplacement(dep, arr, Piecetype::Dame);
        copie.est_en_echec(joueur)
    }

    pub fn materiel_insuffisant(&self) -> bool {

        let mut compt_cav =0;
        let mut compt_piece = 0 ;
        let mut couleur_fou : Vec<usize> = Vec::new(); 

        for l in 0..8 {
            for c in 0..8 {

                if let Some(p) = self.plateau[l][c] {

                    if p.piece != Piecetype::Roi {

                        if p.piece == Piecetype::Pion || p.piece == Piecetype::Dame || p.piece == Piecetype::Tour {
                            return false 
                        }
                        else {
                            compt_piece +=1;
                            if p.piece == Piecetype::Fou {
                                couleur_fou.push((l+c)%2) ;
                            }
                            if p.piece ==Piecetype::Cavalier {
                                compt_cav +=1 
                            }
                        

                        }
  
                    } 
                }
            
            }
        }
    if compt_piece <= 1 { return true }

    if compt_cav==0 && couleur_fou.iter().all(|&x| x == couleur_fou[0]) {
        return true 
    }
    false 
    }

    pub fn perft(&self, profondeur : u32) -> u64 {

        if profondeur == 0 {return 1}
        let mut total =0;
        let prom = [Piecetype::Cavalier,Piecetype::Dame,Piecetype::Fou,Piecetype::Tour];
        for (dep,arr) in self.coups_legaux() {

            if self.est_promotion(dep, arr) {
                
                for promotion in prom {
                    let mut copie = *self ;
                    copie.jouer(dep, arr, promotion).unwrap() ;
                    total+= copie.perft(profondeur-1) ;
                }
            }
            else {
                let mut copie = *self ;
                    copie.jouer(dep, arr, Piecetype::Dame).unwrap() ;
                    total+= copie.perft(profondeur-1) ;
            }
        }
    total
    }

}
