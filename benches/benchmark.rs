use criterion::{black_box, criterion_group, criterion_main, Criterion};

use knight_moves_grid::{knight_moves_bfs, knight_moves_queue};

fn benchmark_bfs(c: &mut Criterion) {
    c.bench_function("bfs_standard", |b| {
        b.iter(|| {
            knight_moves_bfs(black_box(100));
        })
    });
}

fn benchmark_queue(c: &mut Criterion) {
    c.bench_function("bfs_queue", |b| {
        b.iter(|| {
            knight_moves_queue(black_box(100));
        })
    });
}

criterion_group!(benches, benchmark_bfs, benchmark_queue);
criterion_main!(benches);