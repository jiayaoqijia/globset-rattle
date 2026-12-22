// Copyright 2026 The globset-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// The benchmark. It also compiles against the Rust crate `globset`, with which it compares: see README.md.

use std::hint::black_box;
use std::time::Instant;

struct Random {
    state: u64,
}

impl Random {
    fn next(&mut self) -> u64 {
        self.state = self.state.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        self.state >> 24
    }
}

const DIRS: &[&str] = &["src", "src/parse", "tests", "target/debug", "docs", "include/net", "vendor/zlib"];
const EXTS: &[&str] = &["rs", "c", "h", "md", "o", "toml", "txt", "cc"];

// Paths like those of a source tree
fn paths(count: usize) -> Vec<String> {
    let mut r = Random { state: 20261223 };
    let mut out = Vec::new();
    for _ in 0..count {
        let d = DIRS[(r.next() % DIRS.len() as u64) as usize];
        let e = EXTS[(r.next() % EXTS.len() as u64) as usize];
        out.push(format!("{}/file_{}.{}", d, r.next() % 500, e));
    }
    out
}

const GLOBS: &[&str] = &[
    "*.rs", "**/*.{c,h}", "target/**", "docs/*.md", "**/test_*", "[!.]*.toml", "vendor/**/*.o", "src/**/mod.rs",
    "*.txt", "include/**", "**/*.cc", "tests/*_test.rs", "?akefile", "**/.git/**", "*.{png,jpg,gif}", "build/*",
];

const RUNS: usize = 15;

fn timed<F: FnMut() -> usize>(name: &str, mut f: F) {
    let mut best = u64::MAX;
    for _ in 0..RUNS {
        let start = Instant::now();
        black_box(f());
        best = best.min(start.elapsed().as_nanos() as u64);
    }
    println!("{:<40} {:>12} ns", name, best);
}

pub fn all() {
    let ps = paths(1000);
    timed("build 16 globs into a set", || crate::build(black_box(GLOBS)));
    let one = crate::make_set(&GLOBS[..1]);
    timed("*.rs, 1,000 paths", || ps.iter().filter(|p| crate::is_match(&one, black_box(p))).count());
    let two = crate::make_set(&GLOBS[1..2]);
    timed("**/*.{c,h}, 1,000 paths", || ps.iter().filter(|p| crate::is_match(&two, black_box(p))).count());
    let set = crate::make_set(GLOBS);
    timed("16 globs, matches, 1,000 paths", || ps.iter().map(|p| crate::matches(&set, black_box(p))).sum());
}
