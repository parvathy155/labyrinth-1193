use criterion::{black_box, criterion_group, criterion_main, Criterion};
use labyrinth_1193::{labyrinth_astar, labyrinth_bfs};
// comparing plain BFS against A* on a fairly big open maze - this is
// where A*'s "steer toward the goal" advantage should actually show up

fn build_maze(size: usize) -> Vec<Vec<u8>> {
    let mut grid = vec![vec![b'.'; size]; size];
    for r in 0..size {
        for c in 0..size {
            if r == 0 || c == 0 || r == size - 1 || c == size - 1 {
                grid[r][c] = b'#';
            }
        }
    }
    grid[1][1] = b'A';
    grid[size - 2][size - 2] = b'B';
    grid
}

fn bench_bfs(c: &mut Criterion) {
    let grid = build_maze(200);
    c.bench_function("labyrinth_bfs 200x200", |b| {
        b.iter(|| labyrinth_bfs(black_box(&grid)))
    });
}

fn bench_astar(c: &mut Criterion) {
    let grid = build_maze(200);
    c.bench_function("labyrinth_astar 200x200", |b| {
        b.iter(|| labyrinth_astar(black_box(&grid)))
    });
}

criterion_group!(benches, bench_bfs, bench_astar);
criterion_main!(benches);