use crate::board::{Board, Joueur::{self}, Piecetype::*, anti_j, est_dans_plateau};



impl Board {

    pub fn coups_possibles(&self, pos :(usize,usize))-> [[bool;8];8]{
        
        let tab = [[false;8];8];
        
        if  let Some(p) = self.plateau[pos.0][pos.1]  {
        
            match p.piece {
        
                Roi => self.coups_roi(pos, p.joueur),
        
                Cavalier => self.coups_cav(pos, p.joueur),
                
                Dame=> self.coups_dame(pos, p.joueur),

                Fou=> self.coups_fou(pos, p.joueur),
                
                Tour => self.coups_tour(pos, p.joueur),
                
                Pion => self.coups_pion(pos, p.joueur),
            }
        }
        else {
            tab
        }
         
    }

    pub fn glisser(&self, pos :(usize,usize), joueur : Joueur, direction : &[(i32, i32)]) -> [[bool;8];8] {
        let mut tab = [[false;8];8];
        for &(dl,dc) in direction {
            let mut l = pos.0 as i32;
            let mut c = pos.1 as i32;
            loop {
                l = l + dl ;
                c = c +dc ;
                if !est_dans_plateau((l,c)) {break}
                match self.plateau[l as usize][c as usize] {
                    None => {tab[l as usize][c as usize] = true ; continue}
                    Some(p) if p.joueur == joueur => {break}
                    Some(_) => {tab[l as usize][c as usize] = true ; break}
                }
            }
        }
        tab
    }

    pub fn coups_fou(&self, pos :(usize,usize), joueur : Joueur) -> [[bool;8];8] {
        let diag: [(i32, i32); 4]  = [(1,1),(-1,1),(1,-1),(-1,-1)] ;
        self.glisser(pos, joueur,&diag)
    }

    pub fn coups_tour(&self, pos :(usize,usize), joueur : Joueur) -> [[bool;8];8] {
        let droites: [(i32, i32); 4] = [(1,0),(0,1),(-1,0),(0,-1)] ;
        self.glisser(pos, joueur, &droites)
    }

    pub fn coups_dame(&self, pos :(usize,usize), joueur : Joueur) -> [[bool;8];8] {
        let diag_droites: [(i32, i32); 8] = [(1,1),(-1,1),(1,-1),(-1,-1),(1,0),(0,1),(-1,0),(0,-1)] ;
        self.glisser(pos, joueur, &diag_droites)
    }

    pub fn coups_roi(&self, pos: (usize,usize), joueur : Joueur ) -> [[bool;8];8] {
        
        let mut tab = [[false ;8];8] ;
        let (l,c)= (pos.0 as i32, pos.1 as i32) ;
        // On liste les coups possibles
        let arr = [(l+1,c),(l+1,c+1),(l+1,c-1),(l-1,c),(l-1,c+1),(l-1,c-1),(l,c+1),(l,c-1)] ;

        for (i,j) in arr { // puis on itère pour voir lesquels sont jouables

            if est_dans_plateau((i,j)) { 
                    
                match self.plateau[i as usize][j as usize] {
                    None => tab[i as usize][j as usize] = true,
                    Some(q) if q.joueur != joueur => tab[i as usize][j as usize] = true,
                    Some(_) => {}
                    }                        
                }
            }
            tab 
        }

    pub fn coups_cav(&self, pos: (usize,usize), joueur : Joueur ) -> [[bool;8];8] {
            
        let mut tab = [[false ;8];8] ;
            
        // on liste toutes les case possible
            let arr = [(pos.0 as i32+2,pos.1 as i32-1),(pos.0 as i32+2,pos.1 as i32+1),(pos.0 as i32+1,pos.1 as i32+2),(pos.0 as i32 +1,pos.1 as i32-2),
            (pos.0 as i32-2,pos.1 as i32-1),(pos.0 as i32-2,pos.1 as i32+1),(pos.0 as i32-1,pos.1 as i32+2),(pos.0 as i32-1,pos.1 as i32-2)];

            // puis on itère pour voir lesquellessont jouables
            for (i,j) in arr {

                if est_dans_plateau((i,j)) { 
                
                    match self.plateau[i as usize][j as usize] {
                    None => tab[i as usize][j as usize] = true,
                    Some(q) if q.joueur != joueur => tab[i as usize][j as usize] = true,
                    Some(_) => {}
                    }                        
                }
            }

            tab // on renvoie les coups jouables
    } 
           
    pub fn coups_pion(&self,pos:(usize,usize), joueur : Joueur) -> [[bool;8];8] {
        
        let l_dep = if joueur== Joueur::Blanc {1} else {6} ;
        let dir:i32 = if joueur== Joueur::Blanc {1} else {-1} ;
        let mut tab = [[false;8];8] ; 


        //on gère d'abord de face
        let l = (pos.0 as i32) +dir;
        let c = pos.1 as i32 ;

        if est_dans_plateau((l,c)) {

            match self.plateau[l as usize][c as usize] {
                
                None => {//Vide on peut avancer
                    
                    tab[l as usize][c as usize] = true ;
                    
                    if l_dep == pos.0 {//double coup ?
                        
                        let l = l+ dir ;

                        if est_dans_plateau((l,c)) {

                            match self.plateau[l as usize][c as usize] {
                                
                                None => {//Vide on peut avancer    
                                    tab[l as usize][c as usize] = true ;                               
                                }
                                Some(_) => {//on peut pas avancer si la case n'est pas vide
                                }


                            }


                        }
                    }
                } 
                Some(_) => {//on peut pas avancer si la case n'est pas vide
                }

            }
        }

        //on gère maintenant la diag
        let l = (pos.0 as i32) + dir ;

        for d in [1,-1] {

            let c =(pos.1 as i32)+ d ;

            if est_dans_plateau((l, c)) {

                match self.plateau[l as usize][c as usize] {

                    None => {

                        if Some((l as usize,c as usize))==self.en_passant {

                            tab[l as usize][c as usize] = true ;

                        }
                    }
                    Some(p) if p.joueur == anti_j(joueur) => {

                        tab[l as usize][c as usize] = true ;
                    }
                    Some(_) => {}
                }
            }
        }
    tab
    }


}
    
    

    


