use std::io::{self, Write};

use crate::board::{Piecetype::{self}} ;

pub fn str_to_couple(s : &str)-> Option<(usize,usize)> {  
    
    let mut case = s.chars() ;
    let lettre = case.next()?;
    let chiffre = case.next()?;
    
    if case.next().is_some() { return None }
    
    if !('a'..='h').contains(&lettre) { return None }
    
    let c: usize  =  match lettre {
        'a' => 0,
        'b' => 1,
        'c' => 2,
        'd' => 3,
        'e' => 4,
        'f' => 5,
        'g' => 6,
        'h' => 7,
            _  => 8, 
    } ;
    
    let Some(n) = chiffre.to_digit(10) else { return None} ;
    
    if !(1..9).contains(&n) { return None }
    
    let l = (n-1) as usize ;
    
    Some((l,c))

}

pub fn couple_to_str(coord : (usize,usize)) -> Result<String,&'static str>  {
    let mut s = String::new() ;
    match coord.1 {
        0 => s.push_str("a"),
        1 => s.push_str("b"),
        2 => s.push_str("c"),
        3 => s.push_str("d"),
        4 => s.push_str("e"),
        5 => s.push_str("f"),
        6 => s.push_str("g"),
        7 => s.push_str("h"),
        _ => return Err("Coordonnées hors plateau !")
    }
    match coord.0 {
        0 => s.push_str("1"),
        1 => s.push_str("2"),
        2 => s.push_str("3"),
        3 => s.push_str("4"),
        4 => s.push_str("5"),
        5 => s.push_str("6"),
        6 => s.push_str("7"),
        7 => s.push_str("8"),
        _ => return Err("Coordonnées hors plateau !")
    }
    Ok(s)
}

pub fn lire_coup(s :&str) -> Option<((usize,usize),(usize,usize))> {
    
    let mut coup = s.split_whitespace() ;
    let dep = str_to_couple(coup.next()?)?;
    let arr = str_to_couple(coup.next()?)?;
    
    if coup.next().is_some() { return None }
    
    Some((dep,arr))
}

pub fn demander_promotion() -> Option<Piecetype> {
    
    println!("Un pion peut être promu ! Choississez sa promotion !");

    loop {

        print!(">");
        io::stdout().flush().unwrap() ;

        let mut s = String::new() ;
        match io::stdin().read_line(&mut s)  {

            Ok(0) => {return None}
            Err(e) => {eprintln!("mauvais input : {e} "); return None}
            Ok(_) => {}

        }

        match s.trim().to_ascii_lowercase().as_str() {

            "r" => return Some(Piecetype::Tour),
            "q" => return Some(Piecetype::Dame),
            "n" => return Some(Piecetype::Cavalier),
            "b" => return Some(Piecetype::Fou),
             _  => {println!("Mauvais charactère utilisé, veuillez entrer une pièce valide !"); continue}
        
        }  
    }
}
