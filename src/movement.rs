use crate::board::{Board, Joueur::*, Piece, Piecetype::*, est_dans_plateau};



impl Board {


    pub fn coups_possibles(&self, pos :(u8,u8))-> [[bool;8];8]{
        
        let mut tab = [[false;8];8];
        
        if  let Some(p) = self.plateau[pos.0][pos.1]  {
        
            match p.piece {
        
                Piecetype::Roi => tab,
        
                Piecetype::Cavalier => {

                // on liste toutes les case possible
                let arr = [(pos.0+2,pos.1-1),(pos.0+2,pos.1+1),(pos.0+1,pos.1+2),(pos.0+1,pos.1-2),
                (pos.0-2,pos.1-1),(pos.0-2,pos.1+1),(pos.0-1,pos.1+2),(pos.0-1,pos.1-2)];

                // puis on itère pour voir lesquellessont jouables
                for (i,j) in arr {

                    if est_dans_plateau((i,j)) {

                       match self.plateau[i][j] {
                        None => tab[i][j] = true,
                        Some(p_) if p_.joueur != p.joueur => tab[i][j] = true,
                        Some(_) => {}
                       }                        
                    }
                }

                tab} , // on renvoie les coups jouables
                
                Piecetype::Dame=> tab,
                Piecetype::Fou=> tab,
                Piecetype::Tour => tab,
                Piecetype::Pion => {
                    
                    
                    
                    tab},
            }
        }
        else {
            tab
        }
         
        }
    
    

    }


