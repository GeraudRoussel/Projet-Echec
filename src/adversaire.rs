use crate::board::{Board, Fin, Joueur, Piecetype, board_init, cle_position};
use rand::prelude::* ;
use std::collections::HashMap;
use std::sync::LazyLock;

static INIT : LazyLock<Board> = LazyLock::new(|| board_init());


pub fn promotion_random() -> Piecetype {

    let mut rng = rand::rng();

    let tab = [Piecetype::Dame,Piecetype::Cavalier,Piecetype::Tour,Piecetype::Fou] ;

    tab.choose(&mut rng).unwrap().to_owned() 
}

pub fn simuler(n: u32) {
    let (mut mats, mut pats, mut c50, mut matos_ins, mut rep, mut plafond) = (0, 0, 0, 0, 0, 0);
    for _ in 0..n {
        let mut b = board_init();
        let mut historique = HashMap::new();
        historique.insert(cle_position(b), 1);
        let mut fini = false;
        for _ in 0..1000 {
            let Some((d, a)) = b.coup_random() else { break };
            b.jouer(d, a, promotion_random()).unwrap();
            match b.etat_fin(&mut historique) {
                Some(Fin::Mat(_)) => { mats += 1; fini = true; }
                Some(Fin::Pat) => { pats += 1; fini = true; }
                Some(Fin::CinquanteCoups) => { c50 += 1; fini = true; }
                Some(Fin::Materiel) => { matos_ins += 1; fini = true; }
                Some(Fin::Repetition) => { rep += 1; fini = true; }
                None => {}
            }
            if fini { break; }
        }
        if !fini { plafond += 1; }
    }
    println!("mats {mats}, pats {pats}, 50 coups {c50}, matériel {matos_ins}, répétition {rep}, plafond {plafond}");
}

#[derive(Debug,Clone,Copy,PartialEq, Eq, PartialOrd, Ord)]
pub enum HValue {
    NegInf,
    H(i32),
    PosInf,
}

pub fn piece_value(piece : Piecetype) -> i32 {
    match piece {
        Piecetype::Cavalier => 30,
        Piecetype::Dame => 100,
        Piecetype::Fou => 30,
        Piecetype::Tour =>  50,
        Piecetype::Roi => 10000,
        Piecetype::Pion =>  10,
    }
}

pub fn hmax(i: HValue,j: HValue) -> HValue {
    if i>= j {i}
    else {j}
}
pub fn hmin(i : HValue, j: HValue) -> HValue {
    if i>j {j}
    else {i}
}


impl Board {

    pub fn coup_random(&self) -> Option<((usize,usize),(usize,usize))> {
        
         let mut rng = rand::rng() ;

        let tab = self.coups_legaux() ;
        
        let Some(&coup) = tab.choose(&mut rng) else {return None} ;
        
        Some(coup) 
    
    } 
    
    pub fn heuristique(&self)-> HValue {

        let mut eval =0;
        
        if self.demi_coups >= 100 || self.materiel_insuffisant() {
            return HValue::H(0);
        }

        eval += self.score_materiel();
        eval += self.score_position() ;
        //eval += self.score_mouvement() ;
        eval += self.score_developpement() ;

        HValue::H(eval)
    } 

    pub fn score_materiel(&self) -> i32 {//on bonifie la teneur en matériel pur
        let mut score = 0;
        for l in 0..8 {
            for c in 0..8 {

                if  let Some(p)= self.plateau[l][c] {

                    match p.joueur {
                        Joueur::Blanc => score += piece_value(p.piece),
                        Joueur::Noir => score -= piece_value(p.piece)
                    }
                }
            }
        }
    score
    }

    pub fn score_position(&self) -> i32 { // on bonifie la prise du centre pour le moment

        let mut score = 0  ;
        let centre = [(3,3),(3,4),(4,3),(4,4)] ;

        for (l,c) in centre {
            
            if let Some(p) = self.plateau[l][c] {

                match p.joueur {
                    Joueur::Blanc => if p.piece == Piecetype::Pion {score += 30} else {score += 10},
                    Joueur::Noir => if p.piece == Piecetype::Pion {score -= 30} else {score -= 10},
                }
            }
        }
        score
    }
    //j'espère pouvoir finir par mettre en place une système de tableau de position par pièce
    //comme j'ai vu que c'était conseillé sur internet

   /*  pub fn score_mouvement(&self) -> i32 {
        
        let mut score = 0;
        let liste = self.coups_legaux() ;

        for (dep,arr) in liste {

            if let Some(p) = self.plateau[dep.0][dep.1] {

                match p.joueur {
                    Joueur::Blanc => score +=1,
                    Joueur::Noir => score -= 1
                }
            }
        }
        score
    }
*/
    
    pub fn score_developpement(&self) -> i32 {// on bonifie le développement (assez basique pour le moment mdr)

        let mut score = 0;
        let b = &INIT;
        let a_developper = [(0,1),(0,2),(0,5),(0,6),(1,1),(1,2),(1,3),(1,4),(1,5),(1,6),
                                                  (7,1),(7,2),(7,5),(7,6),(6,1),(6,2),(6,3),(6,4),(6,5),(6,6)] ;

        if self.roques.blanc_grand {score+=10}
        if self.roques.blanc_petit {score +=10}
        if self.roques.noir_grand {score -= 10}
        if self.roques.noir_petit {score -= 10}

        for (l,c) in a_developper {
            
            if let Some(p) = b.plateau[l][c] {
                
                let d = if p.joueur == Joueur::Blanc {1} else {-1} ;

                match self.plateau[l][c] {

                    None => if p.piece == Piecetype::Pion {score += d*5} else {score += d*7}
                    Some(q) if q != p => if p.piece == Piecetype::Pion {score += d*5} else {score += d*7}
                    Some(_) => {}
                }
            }
        }

        score
    }

    pub fn min_max(&self, profondeur : i32, mut alpha :  HValue, mut beta :  HValue, max : bool) ->(HValue,Option<((usize,usize),(usize,usize))>) {
        
        let mut coups = self.coups_legaux() ;
        
        if  coups.is_empty() {

            if self.est_en_echec(self.is_playing) { //Mat
                 
                 match self.is_playing {

                    Joueur::Blanc => return (HValue::H(-100000-profondeur), None),
                    Joueur::Noir => return (HValue::H(100000+profondeur), None)
                 }
            }
            return (HValue::H(0),None) // Pat

        }

        if profondeur == 0 {
            
            return (self.heuristique(), None) ;
        
        }

        coups = tri_coup(*self, coups) ;

        if max {

            let mut meilleur_score = HValue::NegInf ;
            let mut meilleur_coup: Option<_> = Some(coups[0]) ;
            

            for (dep, arr) in coups {

                let mut copie = *self ;
                copie.jouer(dep, arr, Piecetype::Dame).unwrap() ;

                let (s,_ ) = copie.min_max(profondeur-1,alpha,beta, !max) ;

                if s > meilleur_score {

                    meilleur_score = s ;
                    meilleur_coup  = Some((dep,arr)) ;

                }

                alpha = hmax(alpha , meilleur_score) ;

                if alpha>= beta {

                    break 

                }

            }

            return (meilleur_score,meilleur_coup)

        }

        else  {

            let mut meilleur_score = HValue::PosInf ;
            let mut meilleur_coup: Option<_> = Some(coups[0]) ;
            

            for (dep, arr) in coups {

                let mut copie = *self ;
                copie.jouer(dep, arr, Piecetype::Dame).unwrap() ;

                let (s,_ ) = copie.min_max(profondeur-1,alpha,beta, !max) ;

                if s < meilleur_score {

                    meilleur_score = s ;
                    meilleur_coup  = Some((dep,arr)) ;
                    
                }

                beta = hmin(beta, meilleur_score);

                if alpha >= beta {

                    break;

                }

            }

            return (meilleur_score,meilleur_coup)

        }
    }

}

pub fn tri_coup(b: Board, mut coup : Vec<((usize,usize),(usize,usize))>) -> Vec<((usize,usize),(usize,usize))> {//objectif : trier coup dans
    // min max pour améliorer l'élagage 
    let l = coup.len() ;

    for i in 0..l {
        for j in (i+1)..l {

            let prem = priorite_coup(b, coup[i].0,coup[i].1);
            let sec = priorite_coup(b, coup[j].0,coup[j].1);

            if prem > sec { 
                
                let stock = coup[i] ;
                coup[i] = coup[j] ;
                coup[j] = stock ;
            }


        }
    }

    coup

}

pub fn priorite_coup(b : Board, dep: (usize,usize), arr : (usize,usize)) -> HValue {

    match (b.plateau[dep.0][dep.1],b.plateau[arr.0][arr.1]) {
        (Some(p),Some(q)) => HValue::H(piece_value(p.piece)-piece_value(q.piece)),
        _ => HValue::H(0)
    }

}