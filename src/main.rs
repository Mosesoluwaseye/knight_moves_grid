use std::io::{self, Read};

use knight_moves_grid::knight_moves_bfs;

fn main() {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input).unwrap();

    let n: usize = input.trim().parse().unwrap();

    let result = knight_moves_bfs(n);

    for row in result {
        for value in row {
            print!("{} ", value);
        }
        println!();
    }
}