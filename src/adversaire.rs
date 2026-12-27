use crate::board::{Board};
use rand::prelude::* ;

impl Board {

    pub fn coup_random(&self) -> Option<((usize,usize),(usize,usize))> {
        
         let mut rng = rand::rng() ;

        let tab = self.coups_legaux() ;
        
        let Some(&coup) = tab.choose(&mut rng) else {return None} ;
        
        Some(coup) 
    
    } 
    
}