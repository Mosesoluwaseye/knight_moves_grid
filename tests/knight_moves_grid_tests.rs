use knight_moves_grid::{knight_moves_bfs, knight_moves_queue};

#[test]
fn test_size_four() {
    let bfs = knight_moves_bfs(4);
    let queue = knight_moves_queue(4);

    assert_eq!(bfs, queue);
    assert_eq!(bfs[0][0], 0);
}

#[test]
fn test_size_eight() {
    let bfs = knight_moves_bfs(8);
    let queue = knight_moves_queue(8);

    assert_eq!(bfs, queue);
}

#[test]
fn test_corner() {
    let bfs = knight_moves_bfs(5);

    assert_eq!(bfs[0][0], 0);
}

#[test]
fn compare_algorithms() {
    let bfs = knight_moves_bfs(10);
    let queue = knight_moves_queue(10);

    assert_eq!(bfs, queue);
}