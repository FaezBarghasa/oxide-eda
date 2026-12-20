use criterion::{Criterion, criterion_group, criterion_main};
use oxide_skills::is_power_of_two;

fn bench_is_power_of_two(c: &mut Criterion) {
    c.bench_function("is_power_of_two_1024", |b| {
        b.iter(|| is_power_of_two(1024))
    });
}

criterion_group!(benches, bench_is_power_of_two);
criterion_main!(benches);
