use crate::board::board_init;


mod board;
mod affichage;
mod movement;



fn main() {
    board_init().affichage() ;
}

