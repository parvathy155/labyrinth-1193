use std::io::{self, Read, Write};
use labyrinth_1193::labyrinth_bfs;
fn main() {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input).expect("couldn't read stdin");
    let mut lines = input.lines();

    let mut first = lines.next().expect("missing n and m").split_whitespace();
    let n: usize = first.next().unwrap().parse().unwrap();
    let _m: usize = first.next().unwrap().parse().unwrap();

    let grid: Vec<Vec<u8>> = (0..n)
        .map(|_| lines.next().expect("missing grid row").bytes().collect())
        .collect();

    let stdout = io::stdout();
    let mut handle = stdout.lock();

    match labyrinth_bfs(&grid) {
        Some((len, path)) => {
            writeln!(handle, "YES").unwrap();
            writeln!(handle, "{}", len).unwrap();
            writeln!(handle, "{}", path).unwrap();
        }
        None => {
            writeln!(handle, "NO").unwrap();
        }
    }
}