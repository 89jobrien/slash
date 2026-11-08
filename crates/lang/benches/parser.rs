//! Benchmarks for the slash-lang parser hot path.

use criterion::{criterion_group, criterion_main, Criterion};
use slash_lang::parser::parse;

fn bench_simple_command(c: &mut Criterion) {
    c.bench_function("parse simple command", |b| {
        b.iter(|| parse("/echo(hi)").unwrap());
    });
}

fn bench_pipeline_chain(c: &mut Criterion) {
    let input = "/Read(Cargo.toml) | /echo && /write(out.txt) || /exec(ls)!";
    c.bench_function("parse pipeline chain", |b| {
        b.iter(|| parse(input).unwrap());
    });
}

fn bench_optional_chain(c: &mut Criterion) {
    let input = "/foo? | /bar? | /baz? | /qux";
    c.bench_function("parse optional chain", |b| {
        b.iter(|| parse(input).unwrap());
    });
}

criterion_group!(
    benches,
    bench_simple_command,
    bench_pipeline_chain,
    bench_optional_chain
);
criterion_main!(benches);
