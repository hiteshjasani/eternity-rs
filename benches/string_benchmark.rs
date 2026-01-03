use std::time::Duration;
use criterion::{black_box, criterion_group, criterion_main, Criterion};


fn bench_human(seconds: u64) -> String {
  use eternity_rs::Eternity;
  Duration::from_secs(seconds).humanize()
}

fn bench_bot(seconds: u64) -> String {
  use eternity_rs::Eternity;
  Duration::from_secs(seconds).robotize()
}

fn bench_etern(seconds: u64) -> String {
  use eternity_rs::Etern;
  Duration::from_secs(seconds).robotize().to_string()
}


fn criterion_benchmark(c: &mut Criterion) {
  c.bench_function("human", |b| b.iter(|| bench_human(black_box((24 * 3600) + 3672))));
  c.bench_function("robot", |b| b.iter(|| bench_bot(black_box((24 * 3600) + 3672))));
  c.bench_function("etern robot", |b| b.iter(|| bench_etern(black_box((24 * 3600) + 3672))));
}

criterion_group!(benches, criterion_benchmark);
criterion_main!(benches);
