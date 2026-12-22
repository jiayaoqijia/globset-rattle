// Copyright 2026 The globset-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Reads the file named on the command line, which tests/oracle wrote, and compares each answer. The first lines of
// tests/oracle say how to read it.

use globset::{ErrorKind, Glob, GlobBuilder, GlobSetBuilder};

// The number at `from`, and where the next item starts.
fn number(data: &[u8], from: usize) -> (u64, usize) {
    let mut i = from;
    let mut value: u64 = 0;
    while i < data.len() && data[i] != b' ' && data[i] != b'\n' {
        value = value.wrapping_mul(10).wrapping_add((data[i] - b'0') as u64);
        i += 1;
    }
    (value, i + 1)
}

fn nibble(b: u8) -> u8 {
    if b >= b'a' { b - b'a' + 10 } else { b - b'0' }
}

// The bytes written as `x` and hex at `from`, and where the next item starts.
fn bytes(data: &[u8], from: usize) -> (Vec<u8>, usize) {
    let mut i = from + 1;
    let mut out = Vec::new();
    while i + 1 < data.len() && data[i] != b' ' && data[i] != b'\n' {
        out.push(nibble(data[i]) * 16 + nibble(data[i + 1]));
        i += 2;
    }
    (out, i + 1)
}

fn build(glob: &str, o: u64) -> Result<Glob, globset::Error> {
    GlobBuilder::new(glob)
        .case_insensitive(o & 1 != 0)
        .literal_separator(o & 2 != 0)
        .backslash_escape(o & 4 != 0)
        .empty_alternates(o & 8 != 0)
        .allow_unclosed_class(o & 16 != 0)
        .build()
}

fn kind(k: ErrorKind) -> (u64, u64, u64) {
    match k {
        ErrorKind::InvalidRecursive => (0, 0, 0),
        ErrorKind::UnclosedClass => (1, 0, 0),
        ErrorKind::InvalidRange(a, b) => (2, a as u64, b as u64),
        ErrorKind::UnopenedAlternates => (3, 0, 0),
        ErrorKind::UnclosedAlternates => (4, 0, 0),
        ErrorKind::NestedAlternates => (5, 0, 0),
        ErrorKind::TooManyNestedAlternates => (6, 0, 0),
        ErrorKind::DanglingEscape => (7, 0, 0),
        ErrorKind::TooManyAlternatives => (9, 0, 0),
    }
}

// Checks one line, from `from`; gives whether it agrees.
fn check(data: &[u8], from: usize) -> bool {
    let line_kind = data[from];
    let at = from + 2;
    if line_kind == b'g' {
        let (o, next) = number(data, at);
        let (glob, next) = bytes(data, next);
        let glob = String::from_utf8(glob).unwrap();
        let at = next + 2;
        let built = build(&glob, o);
        if data[at] == b'e' {
            let (k, next) = number(data, at + 2);
            let (a, next) = number(data, next);
            let (b, _) = number(data, next);
            return match built {
                Err(e) => kind(e.kind) == (k, a, b),
                Ok(_) => false,
            };
        }
        let g = match built {
            Ok(g) => g,
            Err(_) => return false,
        };
        let (n, mut at) = number(data, at + 2);
        for _ in 0..n {
            let (p, next) = bytes(data, at);
            let (bit, next) = number(data, next);
            at = next;
            if g.is_match_bytes(&p) != (bit == 1) {
                return false;
            }
        }
        return true;
    }
    let (n, mut at) = number(data, at);
    let mut b = GlobSetBuilder::new();
    for _ in 0..n {
        let (o, next) = number(data, at);
        let (glob, next) = bytes(data, next);
        at = next;
        let glob = String::from_utf8(glob).unwrap();
        match build(&glob, o) {
            Ok(g) => b.add(g),
            Err(_) => return false,
        }
    }
    let set = b.build().unwrap();
    let (m, next) = number(data, at + 2);
    at = next;
    for _ in 0..m {
        let (p, next) = bytes(data, at);
        let (any, next) = number(data, next);
        let (all, next) = number(data, next);
        let (k, next) = number(data, next);
        at = next;
        let mut expected = Vec::new();
        for _ in 0..k {
            let (i, next) = number(data, at);
            at = next;
            expected.push(i as usize);
        }
        if set.is_match_bytes(&p) != (any == 1) || set.matches_all_bytes(&p) != (all == 1) {
            return false;
        }
        if set.matches_bytes(&p) != expected {
            return false;
        }
    }
    true
}

fn main() {
    let path = match std::env::args().nth(1) {
        Some(path) => path,
        None => {
            println!("name the file that tests/oracle wrote");
            std::process::exit(2);
        }
    };
    let data = match std::fs::read(&path) {
        Ok(data) => data,
        Err(_) => {
            println!("cannot read {}", path);
            std::process::exit(2);
        }
    };
    let mut passed = 0;
    let mut failed = 0;
    let mut from = 0;
    let mut line = 0;
    while from < data.len() {
        line += 1;
        let same = check(&data, from);
        let mut end = from;
        while data[end] != b'\n' {
            end += 1;
        }
        if same {
            passed += 1;
        } else {
            failed += 1;
            if failed < 20 {
                println!("wrong: line {}, of kind {}", line, data[from] as char);
            }
        }
        from = end + 1;
    }
    println!("vector_test: {} passed, {} failed", passed, failed);
    if failed != 0 || passed < 2 {
        std::process::exit(1);
    }
}
