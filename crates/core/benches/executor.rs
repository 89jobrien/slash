//! Benchmarks for the slash-core executor hot path.

use criterion::{criterion_group, criterion_main, Criterion};
use slash_core::executor::{
    CommandOutput, CommandRunner, Execute, ExecutionError, Executor, PipeValue,
};
use slash_lang::parser::ast::Command;
use slash_lang::parser::parse;

struct EchoRunner;

impl CommandRunner for EchoRunner {
    fn run(
        &self,
        cmd: &Command,
        _input: Option<&PipeValue>,
    ) -> Result<CommandOutput, ExecutionError> {
        Ok(CommandOutput::with_stdout(cmd.name.clone().into_bytes()))
    }
}

fn bench_simple_pipeline(c: &mut Criterion) {
    let program = parse("/echo(hi)").unwrap();
    let executor = Executor::new(EchoRunner);
    c.bench_function("execute simple command", |b| {
        b.iter(|| executor.execute(&program).unwrap());
    });
}

fn bench_piped_chain(c: &mut Criterion) {
    let program = parse("/foo | /bar | /baz").unwrap();
    let executor = Executor::new(EchoRunner);
    c.bench_function("execute piped chain", |b| {
        b.iter(|| executor.execute(&program).unwrap());
    });
}

fn bench_optional_chain(c: &mut Criterion) {
    let program = parse("/foo? | /bar? | /baz?").unwrap();
    let executor = Executor::new(EchoRunner);
    c.bench_function("execute all-optional chain", |b| {
        b.iter(|| executor.execute(&program).unwrap());
    });
}

criterion_group!(
    benches,
    bench_simple_pipeline,
    bench_piped_chain,
    bench_optional_chain
);
criterion_main!(benches);
