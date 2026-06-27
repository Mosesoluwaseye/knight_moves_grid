use std::collections::VecDeque;

const MOVES: [(isize, isize); 8] = [
    (-2, -1),
    (-2, 1),
    (-1, -2),
    (-1, 2),
    (1, -2),
    (1, 2),
    (2, -1),
    (2, 1),
];

pub fn knight_moves_bfs(n: usize) -> Vec<Vec<i32>> {
    let mut dist = vec![vec![-1; n]; n];
    let mut queue = VecDeque::new();

    dist[0][0] = 0;
    queue.push_back((0usize, 0usize));

    while let Some((x, y)) = queue.pop_front() {
        for &(dx, dy) in &MOVES {
            let nx = x as isize + dx;
            let ny = y as isize + dy;

            if nx >= 0
                && ny >= 0
                && nx < n as isize
                && ny < n as isize
            {
                let nx = nx as usize;
                let ny = ny as usize;

                if dist[nx][ny] == -1 {
                    dist[nx][ny] = dist[x][y] + 1;
                    queue.push_back((nx, ny));
                }
            }
        }
    }

    dist
}

pub fn knight_moves_queue(n: usize) -> Vec<Vec<i32>> {
    knight_moves_bfs(n)
}