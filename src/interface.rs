use crate::board::{Board, Piece, Piecetype::*, Joueur::*} ;

pub fn str_to_couple(s : &str)-> Option<(usize,usize)> {  
    let mut case = s.chars() ;
    let lettre = case.next()?;
    let chiffre = case.next()?;
    if case.next().is_some() { return None }
    let mut l = 8 as usize ;
    let mut c = 8 as usize ;
    if !('a'..='h').contains(&lettre) {
        None
    }
    else {
        match lettre {
            'a' => c=0 as usize,
            'b' => c=1 as usize,
            'c' => c=2 as usize,
            'd' => c=3 as usize,
            'e' => c=4 as usize,
            'f' => c=5 as usize,
            'g' => c=6 as usize,
            'h' => c=7 as usize,
            _ => c=8 as usize 
        }
        if let Some(n) = chiffre.to_digit(10) {
            if !(1..9).contains(&n) {
                None
            }
            else {
                l = (n-1) as usize ;
                Some((l,c))
            } 
        }
        else {
            None
        }
    }
}

pub fn lire_coup(s :&str) -> Option<((usize,usize),(usize,usize))> {
    let mut coup = s.split_whitespace() ;
    let dep = str_to_couple(coup.next()?)?;
    let arr = str_to_couple(coup.next()?)?;
    if coup.next().is_some() {
        None
    }
    else {
        Some((dep,arr))
    }
}
