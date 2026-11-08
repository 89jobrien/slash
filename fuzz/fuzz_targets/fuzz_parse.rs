//! Fuzzes the full Slash parser with arbitrary UTF-8 input.

#![no_main]
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    if let Ok(input) = std::str::from_utf8(data) {
        let _ = slash_lang::parser::parse(input);
    }
});
