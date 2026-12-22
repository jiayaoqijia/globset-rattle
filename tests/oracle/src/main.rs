// Copyright 2026 The globset-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

//! Writes cases for the vector test, with the answers of the Rust crate `globset` 0.4.22. Each line is one case:
//!
//! - `g OPTS xGLOB : e KIND A B` for a glob that the crate refuses, with the kind's number and, for a range, its ends;
//! - `g OPTS xGLOB : m N xPATH BIT ...` for a glob that it accepts, with whether it matches each of N paths;
//! - `s N OPTS xGLOB ... : M xPATH ANY ALL K I ...` for a set of N globs, with, for each of M paths, whether some glob
//!   matches, whether all do, and the K places of those that match.
//!
//! OPTS has a bit for each option: 1 case_insensitive, 2 literal_separator, 4 backslash_escape, 8 empty_alternates,
//! 16 allow_unclosed_class. Texts are written as `x` and hex.

use globset::{Candidate, Glob, GlobBuilder, GlobSetBuilder};

struct Random {
    state: u64,
}

impl Random {
    fn next(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }

    fn below(&mut self, end: u64) -> u64 {
        self.next() % end
    }
}

fn hex(out: &mut String, bytes: &[u8]) {
    out.push_str(" x");
    for b in bytes {
        out.push_str(&format!("{:02x}", b));
    }
}

const PIECES: &[&str] = &[
    "a", "b", "c", "/", "/", "*", "*", "**", "**/", "/**", "/**/", "?", ".", "x", "-", "A", "B", "é", "É", "中", "[ab]",
    "[!a-c]", "[a-]", "[]a]", "[^/]", "[/]", "[.-0]", "[-/]", "[[:digit:]]", "[[:alpha:]]", "[[:foo:]]", "[[:x]", "[é-ü]",
    "[a-é]", "[É]", "[A-Z]", "[Z-a]", "[b-a]", "[", "]", "{", "}", ",", "{a,b}", "{,a}", "{a,}", "{*,b/**}", "{{a,b},c}",
    "{}", "\\", "\\*", "\\[", "\\/", "*.rs", ".txt", "src/", "**/*.c", "{a,{b,{c,d}}}", "[[]", "[!]]", "[\\]]",
];

const BYTES: &[&str] = &["a", "b", "c", "/", "/", "x", ".", "-", "A", "B", "é", "É", "中", "]", "*", "[", "{", ",", "rs", "src"];

fn glob_text(r: &mut Random) -> String {
    let mut g = String::new();
    for _ in 0..r.below(9) {
        g.push_str(PIECES[r.below(PIECES.len() as u64) as usize]);
    }
    g
}

// A path from the glob's own text, with its special characters changed or left out, or one made at random.
fn path_for(r: &mut Random, glob: &str) -> Vec<u8> {
    let mut p = String::new();
    if r.below(2) == 0 {
        for c in glob.chars() {
            match c {
                '*' => {
                    for _ in 0..r.below(3) {
                        p.push_str(BYTES[r.below(BYTES.len() as u64) as usize]);
                    }
                }
                '?' => p.push_str(BYTES[r.below(BYTES.len() as u64) as usize]),
                '[' | ']' | '{' | '}' | ',' | '!' | '^' | '\\' => {
                    if r.below(3) == 0 {
                        p.push(c);
                    }
                }
                c => p.push(c),
            }
        }
    } else {
        for _ in 0..r.below(8) {
            p.push_str(BYTES[r.below(BYTES.len() as u64) as usize]);
        }
    }
    let mut bytes = p.into_bytes();
    if r.below(20) == 0 {
        bytes.push(0xff);
    }
    bytes
}

fn options(r: &mut Random) -> u64 {
    let mut o = r.below(32);
    // The crate's default on Unix is to escape with `\`
    if r.below(3) != 0 {
        o |= 4;
    }
    o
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

fn kind(e: &globset::Error) -> String {
    use globset::ErrorKind::*;
    match e.kind() {
        InvalidRecursive => "0 0 0".to_string(),
        UnclosedClass => "1 0 0".to_string(),
        InvalidRange(a, b) => format!("2 {} {}", *a as u32, *b as u32),
        UnopenedAlternates => "3 0 0".to_string(),
        UnclosedAlternates => "4 0 0".to_string(),
        NestedAlternates => "5 0 0".to_string(),
        TooManyNestedAlternates => "6 0 0".to_string(),
        DanglingEscape => "7 0 0".to_string(),
        _ => "8 0 0".to_string(),
    }
}

fn main() {
    let path = std::env::args().nth(1).expect("name the file to write");
    let count: u64 = std::env::args().nth(2).map(|c| c.parse().unwrap()).unwrap_or(40000);
    let mut out = String::new();
    let mut r = Random { state: 11 };
    let mut disagree = 0;
    for case in 0..count {
        if case % 4 != 3 {
            let glob = glob_text(&mut r);
            let o = options(&mut r);
            out.push_str(&format!("g {}", o));
            hex(&mut out, glob.as_bytes());
            match build(&glob, o) {
                Err(e) => out.push_str(&format!(" : e {}\n", kind(&e))),
                Ok(g) => {
                    let m = g.compile_matcher();
                    let n = 1 + r.below(6);
                    out.push_str(&format!(" : m {}", n));
                    for _ in 0..n {
                        let p = path_for(&mut r, &glob);
                        hex(&mut out, &p);
                        let hit = m.is_match_candidate(&Candidate::from_bytes(&p));
                        out.push_str(if hit { " 1" } else { " 0" });
                    }
                    out.push('\n');
                }
            }
        } else {
            let mut globs: Vec<(String, u64)> = Vec::new();
            for _ in 0..1 + r.below(6) {
                let glob = glob_text(&mut r);
                let o = options(&mut r);
                if build(&glob, o).is_ok() {
                    globs.push((glob, o));
                }
            }
            let mut b = GlobSetBuilder::new();
            let mut matchers = Vec::new();
            for (g, o) in &globs {
                let built = build(g, *o).unwrap();
                matchers.push(built.compile_matcher());
                b.add(built);
            }
            let set = b.build().unwrap();
            out.push_str(&format!("s {}", globs.len()));
            for (g, o) in &globs {
                out.push_str(&format!(" {}", o));
                hex(&mut out, g.as_bytes());
            }
            let n = 1 + r.below(6);
            out.push_str(&format!(" : {}", n));
            for _ in 0..n {
                let from = if globs.is_empty() { String::new() } else { globs[r.below(globs.len() as u64) as usize].0.clone() };
                let p = path_for(&mut r, &from);
                hex(&mut out, &p);
                let c = Candidate::from_bytes(&p);
                let hits = set.matches_candidate(&c);
                out.push_str(&format!(
                    " {} {} {}",
                    set.is_match_candidate(&c) as u8,
                    set.matches_all_candidate(&c) as u8,
                    hits.len()
                ));
                for h in &hits {
                    out.push_str(&format!(" {}", h));
                }
                let one_by_one: Vec<usize> =
                    (0..matchers.len()).filter(|&i| matchers[i].is_match_candidate(&c)).collect();
                if one_by_one != hits {
                    disagree += 1;
                    if disagree <= 10 {
                        eprintln!("set and matchers differ: {:?} on {:?}", globs, String::from_utf8_lossy(&p));
                    }
                }
            }
            out.push('\n');
        }
    }
    if let Some(dir) = std::path::Path::new(&path).parent() {
        std::fs::create_dir_all(dir).unwrap();
    }
    std::fs::write(&path, out).unwrap();
    eprintln!("{} cases, {} where the set and the matchers differ", count, disagree);
}
