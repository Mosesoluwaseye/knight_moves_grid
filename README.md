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
| Standard BFS |      ~222 µs |
| Queue BFS    |      ~246 µs |

---

## Benchmark Interpretation

Both algorithms compute the minimum number of knight moves from every square to the top-left corner of the chessboard.

Both implementations have identical asymptotic complexity:

* Time Complexity: O(n²)
* Space Complexity: O(n²)

The benchmark shows that the Standard BFS implementation performs slightly better than the Queue-Based BFS implementation on this workload.

Measured execution times:

* Standard BFS: approximately 222 µs
* Queue BFS: approximately 246 µs

The difference is caused by implementation overhead rather than algorithmic complexity. Both algorithms visit every square exactly once, but the Standard BFS introduces fewer constant-factor costs during execution. Despite this small performance difference, both implementations are efficient and satisfy the problem constraints.

---

## Project Structure

```text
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

```bash
cargo run
```

To provide input from a file:

```bash
cargo run < input.txt
```

---

## Running Tests

```bash
cargo test
```

All unit tests verify that both algorithms produce identical results for several chessboard sizes.

---

## Running Benchmarks

```bash
cargo bench
```

Criterion executes both implementations, measures their execution times, and generates a performance comparison.

---

## Project Features

* Two independent BFS implementations
* Automatic unit tests
* Criterion performance benchmarks
* Complexity analysis
* Benchmark interpretation
* Modular Rust project structure
* Compatible with the CSES problem requirements
