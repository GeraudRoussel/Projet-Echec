use crate::board::{Board, Joueur::{self, *}, Piece, Piecetype::*, est_dans_plateau, somme_plateau_bool};



impl Board {


    pub fn coups_possibles(&self, pos :(usize,usize))-> [[bool;8];8]{
        
        let mut tab = [[false;8];8];
        
        if  let Some(p) = self.plateau[pos.0][pos.1]  {
        
            match p.piece {
        
                Piecetype::Roi => self.coups_roi(pos, p.joueur),
        
                Piecetype::Cavalier => self.coups_cav(pos, p.joueur),
                
                Piecetype::Dame=> tab,
                Piecetype::Fou=> tab,
                Piecetype::Tour => tab,
                Piecetype::Pion => self.coups_pion(pos, p.joueur),
            }
        }
        else {
            tab
        }
         
        }

        pub fn compte_coup_possible(&self) -> i32 {
            let mut compteur= 0 ;
            for i in 0..8 {
                for j in 0..8 {
                    compteur = compteur + somme_plateau_bool(self.coups_possibles((i as usize, j as usize)))
                }
            }
            compteur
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

                tab}  // on renvoie les coups jouables
       

        pub fn coups_pion(&self, pos:(usize,usize), joueur : Joueur) -> [[bool;8];8] {
            let mut tab = [[false;8];8];
            
            // on vérifie la couleur de la pièce 
                if joueur == Blanc {
                    
                    //on regarde où se situe le pion pour savoir si c'est son premier cpup et on initialise les coups possibles 
                    if pos.0 == 1 {

                       let face = [(pos.0 as i32 +1,pos.1 as i32),(pos.0 as i32+2,pos.1 as i32)] ;
                       let diag = [(pos.0 as i32+1,pos.1 as i32+1),(pos.0 as i32 +1,pos.1 as i32-1)];

                       let (l,c) = face[0];
                       if est_dans_plateau((l,c)) {

                                let (l,c) = (l as usize, c as usize) ;
                                match self.plateau[l][c] {

                                    // cascade pour voir si on peut joueur deux cases devant 
                                    None => {
                                        tab[l][c] = true ; 

                                        let (l,c) = face[1];
                                        if est_dans_plateau((l,c)) {

                                            let (l,c) = (l as usize, c as usize) ;
                                            match self.plateau[l][c] {
                                                None => tab[l][c] = true ,
                                                Some(_) => {} //on peut pas manger de face
                                            }
                                        }
                                    }
                                    //on peut pas manger de face
                                    Some(_) => {} 
                                }
                            }
                       

                       for (i,j) in diag { // puis sur la diagonale 

                            if est_dans_plateau((i,j)) {

                                let (i,j) = (i as usize, j as usize) ;
                                match self.plateau[i][j] {
                                    None => {},
                                    Some(q) if q.joueur != joueur => tab[i][j] = true, //on peut juste se déplacer en mangeant sur la diag 
                                    Some(_) => {} 
                                }
                            }
                       }
                    }
                    else {

                        let (l,c) = (pos.0 as i32 +1 , pos.1 as i32);
                        let diag = [(pos.0 as i32+1,pos.1 as i32+1),(pos.0 as i32 +1,pos.1 as i32-1)];
                        
                        // d'abord de face 
                        if est_dans_plateau((l,c)) {

                            let (l,c)=(l as usize, c as usize) ;
                            match self.plateau[l][c] {
                                None => tab[l][c]=true ,
                                Some(_) => {}
                            }
                        }
                        for (i,j) in diag { // puis sur la diagonale 

                            if est_dans_plateau((i,j)) {

                                let (i,j) = (i as usize, j as usize) ;
                                match self.plateau[i][j] {
                                    None => {},
                                    Some(q) if q.joueur != joueur => tab[i][j] = true, //on peut juste se déplacer en mangeant sur la diag 
                                    Some(_) => {} 
                                }
                            }
                        }
                    }
                }
                else {
                    //on regarde où se situe le pion pour savoir si c'est son premier cpup et on initialise les coups possibles 
                    if pos.0 == 6 {

                       let face = [(pos.0 as i32-1,pos.1 as i32),(pos.0 as i32-2,pos.1 as i32)] ;
                       let diag = [(pos.0 as i32-1,pos.1 as i32 +1),(pos.0 as i32-1,pos.1 as i32 -1)];

                       let (l,c) = face[0];
                       if est_dans_plateau((l,c)) {

                                let (l,c) = (l as usize, c as usize) ;
                                match self.plateau[l][c] {

                                    // cascade pour voir si on peut joueur deux cases devant 
                                    None => {
                                        tab[l][c] = true ; 

                                        let (l,c) = face[1];
                                        if est_dans_plateau((l,c)) {

                                            let (l,c) = (l as usize, c as usize) ;
                                            match self.plateau[l][c] {
                                                None => tab[l][c] = true ,
                                                Some(_) => {} //on peut pas manger de face
                                            }
                                        }
                                    }
                                    //on peut pas manger de face
                                    Some(_) => {} 
                                }
                            }
                       

                       for (i,j) in diag { // puis sur la diagonale 

                            if est_dans_plateau((i,j)) {

                                let (i,j) = (i as usize, j as usize) ;
                                match self.plateau[i][j] {
                                    None => {},
                                    Some(q) if q.joueur != joueur => tab[i][j] = true, //on peut juste se déplacer en mangeant sur la diag 
                                    Some(_) => {} 
                                }
                            }
                       }
                    }
                    else {

                        let (l,c) = (pos.0 as i32 -1 , pos.1 as i32);
                        let diag = [(pos.0 as i32-1,pos.1 as i32 +1),(pos.0 as i32-1,pos.1 as i32 -1)];

                    
                        if est_dans_plateau((l,c)) {

                                let (l,c) = (l as usize, c as usize) ;

                                match self.plateau[l][c] {
                                    None => tab[l][c] = true,
                                    //on peut pas manger de face
                                    Some(_) => {} 
                                }
                            }

                        for (i,j) in diag { // puis sur la diagonale 

                            if est_dans_plateau((i,j)) {

                                let (i,j) = (i as usize, j as usize) ;
                                match self.plateau[i][j] {
                                    None => {},
                                    Some(q) if q.joueur != joueur => tab[i][j] = true, //on peut juste se déplacer en mangeant sur la diag 
                                    Some(_) => {} 
                                }
                            }
                       }
                    }
                }
                    tab}
                
    }
    
    

    


