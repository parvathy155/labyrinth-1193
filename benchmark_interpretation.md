Benchmark Interpretation — Labyrinth (CSES 1193)
Results (200x200 open grid, no internal walls)
Algorithm	Time (median)
labyrinth_bfs	1.377 ms
labyrinth_astar	3.098 ms
What this shows
Plain BFS was about 2.2x faster than A* on this benchmark. This is the opposite of what is usually assumed about A* vs. BFS, so it is worth explaining why.

A* is normally faster than BFS on mazes with lots of walls and dead ends, because its heuristic (Manhattan distance to the goal) lets it skip exploring branches that clearly lead away from the target. BFS, by contrast, expands outward equally in every direction regardless of where the goal is.

However, the maze used in this benchmark is a large, empty 200x200 grid with only a border wall — there are no internal obstacles. In an open grid like this, almost every cell BFS visits is already on, or very close to, a shortest path to the goal, so the heuristic in A* has very little wasted exploration to prevent. At the same time, A* has extra per-step overhead that BFS does not: it maintains a priority queue (binary heap) instead of a plain FIFO queue, and it computes the Manhattan-distance heuristic for every neighbor it considers. On an open grid, that extra bookkeeping cost is paid on every step without much being saved in return, which is why A* ends up slower here.

Conclusion: for open, mostly-unobstructed grids, plain BFS is the more efficient choice. A*'s advantage becomes clear on mazes with many walls and dead-end corridors, where its heuristic actively prunes large sections of the search space that BFS would otherwise waste time exploring. Both algorithms still find a shortest path of the same length in every case (verified in test_algorithms_agree_on_random_mazes in lib.rs); the difference here is purely speed, not correctness.

