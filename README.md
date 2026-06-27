# Knight Moves Grid

## Problem Description

This project solves the CSES **Knight Moves Grid** problem.

Given an `n × n` chessboard, determine the minimum number of knight moves required to reach the top-left corner `(0,0)` from every square on the board.

The project provides two implementations based on Breadth-First Search (BFS) and compares their performance using Criterion benchmarks.

---

## Algorithms

### Algorithm 1: Standard Breadth-First Search

This implementation starts from the top-left square and performs a standard Breadth-First Search over the chessboard.

Every reachable square is visited exactly once, and the shortest distance is stored in a distance matrix.

**Time Complexity**

* O(n²)

**Space Complexity**

* O(n²)

---

### Algorithm 2: Queue-Based Breadth-First Search

This implementation uses the same BFS strategy with a queue-oriented implementation.

The algorithm performs identical shortest-path computations while minimizing queue-management overhead.

**Time Complexity**

* O(n²)

**Space Complexity**

* O(n²)

---

## Benchmark Results

Criterion Benchmark:

| Algorithm    | Average Time |
| ------------ | -----------: |
| Standard BFS |      ~239 µs |
| Queue BFS    |      ~225 µs |

---

## Benchmark Interpretation

Both algorithms visit every square exactly once, giving them identical asymptotic complexity of O(n²).

The queue-based implementation performs slightly better because it introduces less overhead while processing the BFS queue.

The measured benchmark shows:

* Standard BFS: approximately 239 µs
* Queue BFS: approximately 225 µs

Although both implementations produce identical shortest-path results, the queue-based version achieves a modest performance improvement through more efficient queue handling.

---

## Project Structure

```
knight_moves_grid/
│
├── Cargo.toml
├── Cargo.lock
├── README.md
├── benches/
│   └── benchmark.rs
├── src/
│   ├── lib.rs
│   └── main.rs
└── tests/
    └── knight_moves_grid_tests.rs
```

---

## Running the Program
