//! Demonstrates injecting a custom `OutputSink` to capture redirect output
//! (`>` / `>>`) in memory instead of writing to disk.
//!
//! `OutputSink` is a DIP port on `Executor` — the production code uses
//! `FsOutputSink` (real filesystem), while tests and this example use an
//! in-memory alternative.
//!
//! Run with: `cargo run -p slash-lib --example output_sink`

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use slash_lang::parser::parse;
use slash_lib::env::SlenvLoader;
use slash_lib::executor::{Execute, ExecutionError, Executor, OutputSink};
use slash_lib::registry::CommandRegistry;

/// In-memory sink that accumulates writes keyed by path.
///
/// Wrapped in `Rc<RefCell<...>>` so the caller can hold a reference to
/// inspect captured data after the executor takes ownership of the sink.
#[derive(Clone, Default)]
struct MemSink(Rc<RefCell<HashMap<String, Vec<u8>>>>);

impl MemSink {
    fn get(&self, path: &str) -> Option<String> {
        self.0
            .borrow()
            .get(path)
            .map(|b| String::from_utf8_lossy(b).into_owned())
    }
}

impl OutputSink for MemSink {
    fn write_truncate(&self, path: &str, data: &[u8]) -> Result<(), ExecutionError> {
        self.0.borrow_mut().insert(path.to_owned(), data.to_vec());
        Ok(())
    }

    fn write_append(&self, path: &str, data: &[u8]) -> Result<(), ExecutionError> {
        self.0
            .borrow_mut()
            .entry(path.to_owned())
            .or_default()
            .extend_from_slice(data);
        Ok(())
    }
}

fn main() {
    // Keep a clone of the sink so we can inspect it after execution.
    let sink = MemSink::default();
    let sink_ref = sink.clone(); // same underlying Rc

    let registry = CommandRegistry::new(SlenvLoader::empty());
    let executor = Executor::with_sink(registry, sink);

    // Redirect truncate: each write replaces the previous content.
    executor
        .execute(&parse("/echo(first line) > /virtual/out.txt").unwrap())
        .unwrap();
    executor
        .execute(&parse("/echo(second line) > /virtual/out.txt").unwrap())
        .unwrap();

    // Redirect append: writes accumulate.
    executor
        .execute(&parse("/echo(appended) >> /virtual/out.txt").unwrap())
        .unwrap();

    // Inspect via the retained clone — no files were touched.
    let content = sink_ref.get("/virtual/out.txt").unwrap_or_default();
    println!("captured at /virtual/out.txt:\n---\n{content}---");

    // The default Executor uses FsOutputSink (real filesystem).
    let registry2 = CommandRegistry::new(SlenvLoader::empty());
    let fs_executor = Executor::new(registry2);
    let tmp = std::env::temp_dir().join("slash_sink_example.txt");
    fs_executor
        .execute(&parse(&format!("/echo(real file) > {}", tmp.display())).unwrap())
        .unwrap();
    println!(
        "real file: {}",
        std::fs::read_to_string(&tmp).unwrap().trim_end()
    );
    std::fs::remove_file(&tmp).ok();
}
