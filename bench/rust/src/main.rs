// Copyright 2026 The globset-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

#[path = "../../src/times.rs"]
mod times;

use globset::{Glob, GlobSet, GlobSetBuilder};

pub(crate) fn make_set(globs: &[&str]) -> GlobSet {
    let mut b = GlobSetBuilder::new();
    for g in globs {
        b.add(Glob::new(g).unwrap());
    }
    b.build().unwrap()
}

pub(crate) fn build(globs: &[&str]) -> usize {
    make_set(globs).len()
}

pub(crate) fn is_match(set: &GlobSet, path: &str) -> bool {
    set.is_match(path)
}

pub(crate) fn matches(set: &GlobSet, path: &str) -> usize {
    set.matches(path).len()
}

fn main() {
    times::all();
}
