use criterion::{
    black_box, criterion_group, criterion_main, Criterion,
};
use salary_queries_btree::solver::{solve_btree, solve_fenwick};
use std::time::Duration;

fn generate_input(n: usize, q: usize) -> String {
    let mut input = format!("{} {}\n", n, q);

    for i in 0..n {
        let salary = ((i * 7919) % 1_000_000) + 1;
        input.push_str(&format!("{} ", salary));
    }

    input.push('\n');

    for i in 0..q {
        if i % 2 == 0 {
            let employee = (i % n) + 1;
            let new_salary = ((i * 104729) % 1_000_000) + 1;

            input.push_str(&format!("! {} {}\n", employee, new_salary));
        } else {
            let low = ((i * 3571) % 1_000_000) + 1;
            let high = low + 100_000;

            input.push_str(&format!("? {} {}\n", low, high));
        }
    }

    input
}

fn benchmark_salary_queries(c: &mut Criterion) {
    let workloads = [
        (1_000, 1_000),
        (10_000, 10_000),
        (50_000, 50_000),
        (100_000, 100_000),
    ];

    for (n, q) in workloads {
        let input = generate_input(n, q);

        let group_name = format!(
            "Salary Queries - {} employees - {} operations",
            n, q
        );

        let mut group = c.benchmark_group(group_name);

        group.sample_size(30);
        group.measurement_time(Duration::from_secs(5));

        group.bench_function("Custom B-Tree", |b| {
            b.iter(|| solve_btree(black_box(&input)))
        });

        group.bench_function("Fenwick Tree", |b| {
            b.iter(|| solve_fenwick(black_box(&input)))
        });

        group.finish();
    }
}

criterion_group!(benches, benchmark_salary_queries);
criterion_main!(benches);
