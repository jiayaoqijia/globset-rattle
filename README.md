<p align="center">
  <img src="docs/logo.svg" width="112" alt="" />
</p>

<h1 align="center">globset-rattle</h1>

<p align="center">
  <strong>Globs for paths, with a proof that a match means what the glob says</strong>
  <br />
  The Rust crate <a href="https://github.com/BurntSushi/ripgrep/tree/master/crates/globset"><code>globset</code></a>, rewritten in <a href="https://github.com/anthropics/rattle">Rattle</a>
</p>

<p align="center">
  <a href="#formal-verification"><img src="https://img.shields.io/badge/proofs-machine--checked-brightgreen" alt="proofs: machine-checked" /></a>
  <img src="https://img.shields.io/badge/unsafe-none-brightgreen" alt="unsafe: none" />
  <img src="https://img.shields.io/badge/axioms-none-brightgreen" alt="axioms: none" />
  <a href="#tests"><img src="https://img.shields.io/badge/tested%20against%20globset%200.4.22-40%2C000%20cases-blue" alt="tested against globset 0.4.22: 40,000 cases" /></a>
  <a href="#security"><img src="https://img.shields.io/badge/status-research%2C%20unaudited-orange" alt="status: research, unaudited" /></a>
</p>

<p align="center">
  <a href="https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56"><img src="https://img.shields.io/badge/Rattle-3237c1496-blue?logo=anthropic&amp;logoColor=white" alt="Rattle: 3237c1496" /></a>
  <a href="https://github.com/BurntSushi/ripgrep/tree/master/crates/globset"><img src="https://img.shields.io/badge/port%20of-globset-dea584?logo=rust&amp;logoColor=white" alt="port of: globset" /></a>
  <img src="https://img.shields.io/badge/platform-x86--64%20Linux-555555?logo=linux&amp;logoColor=white" alt="platform: x86-64 Linux" />
  <a href="#use-it-with-an-ai-model"><img src="https://img.shields.io/badge/AI%20skill-included-d97757?logo=claude&amp;logoColor=white" alt="AI skill: included" /></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-GPL--3.0-a42e2b?logo=gnu&amp;logoColor=white" alt="license: GPL-3.0" /></a>
</p>

<p align="center">
  <a href="#quickstart">Quickstart</a> &middot;
  <a href="#formal-verification">Formal verification</a> &middot;
  <a href="#what-it-took">What it took</a> &middot;
  <a href="#design">Design</a> &middot;
  <a href="#api">API</a> &middot;
  <a href="#tests">Tests</a> &middot;
  <a href="#benchmarks">Benchmarks</a> &middot;
  <a href="#use-it-with-an-ai-model">AI skill</a> &middot;
  <a href="#faq">FAQ</a>
</p>

---

> [!WARNING]
> **This is a research project, and it isn't ready for production.** Rattle is itself a research preview, and
> nobody has audited this code for security. The interface may change without notice.

> [!IMPORTANT]
> **Proved:** a glob matches a path exactly when its tokens say so, a set answers as its globs do, and a set has the
> globs that were added to its builder, in that order; `GlobSetBuilder::build` always gives Ok. A glob that
> `GlobBuilder::build` or `Glob::new` gives has the builder's text and options. **Tested, but not proved:** that the
> parser reads a glob as the crate does, so which tokens a glob gets, and when `GlobBuilder::build` and `Glob::new` give
> an error. The parser is proved not to panic.
> **Missing:** `GlobMatcher`, `Candidate`, `Glob::regex`, serde, and of the crate's strategies, its prefilter by
> Aho-Corasick and its `RegexSet`. The [whole list](#what-is-missing) is below.
> **Limits:** as in the crate, `?` and a class stand for one byte, so they don't match a letter such as `é`, which has
> two bytes in UTF-8. The contracts speak of the answers, not of the time a call takes. Compiling
> a glob takes time that grows with the square of its length: 8,192 characters, `a*` again and again, took 0.28 s. So limit
> the length of a glob from a stranger. A glob that fits none of the
> strategies is matched one token at a time, a pass over the path for each, and is then several times slower than the
> crate.

A glob such as `**/*.{c,h}` says which paths a tool takes, ignores or protects, and a mistake in matching shows up as a
file that was skipped or a secret that was copied. Here a glob is compiled to tokens, and it is proved, for every glob
and every path, that the matcher says yes exactly when the definition of those tokens does. A set of globs is proved to
give the answers of its globs.

```rust
use globset::{Glob, GlobBuilder, GlobSetBuilder};

let rust = Glob::new("*.rs").unwrap();
println!("{} {}", rust.is_match("src/main.rs"), rust.is_match("README.md"));        // true false

// With `literal_separator`, `*` stops at `/`
let top = GlobBuilder::new("*.rs").literal_separator(true).build().unwrap();
println!("{} {}", top.is_match("main.rs"), top.is_match("src/main.rs"));            // true false

let mut b = GlobSetBuilder::new();
b.add(Glob::new("**/*.{c,h}").unwrap());
b.add(Glob::new("target/**").unwrap());
b.add(Glob::new("[!.]*.toml").unwrap());
let set = b.build().unwrap();
println!("{:?}", set.matches("src/lib/util.h"));                                    // [0]
println!("{:?}", set.matches("target/debug/app"));                                  // [1]
println!("{:?}", set.matches("Cargo.toml"));                                        // [2]
```

| Claim | Basis |
|:--|:--|
| `Glob::is_match` says yes exactly when one of the glob's sequences of tokens matches the whole path, by the definition of each token | **Proved**, for every glob, every path and all options |
| The crate's strategies, a literal path, `**/name`, `*.ext`, `**/*.ext`, `pre*post` and `dir/**`, each give that answer | **Proved**, for every glob of that shape and every path |
| `GlobSet` gives the answers of its globs: whether some match, whether all do, and which, in order | **Proved**, for every set and path |
| A set's index by the last byte of the path leaves out no glob that matches | **Proved**, for every set and path |
| Nothing panics or overflows, and every call ends, the parser included | **Proved**, for every input |
| It parses, refuses and matches as the Rust crate does, in 40,000 cases | **Tested** |
| Building a set of 16 globs takes under a tenth of the time of the Rust crate, `*.rs` and `**/*.{c,h}` match in about half its time, and `matches` of 16 globs takes 1.25 times as long | **Measured**, on one machine |

Rattle's standard library has no globs.

## Features

- **The crate's syntax**: `?`, `*`, `**` at the start, the end and between slashes, classes with ranges, `!` and `^`,
  POSIX classes such as `[[:digit:]]`, groups of alternatives inside each other, and `\` escapes.
- **The crate's five options**: `case_insensitive`, `literal_separator`, `backslash_escape`, `empty_alternates` and
  `allow_unclosed_class`, with its defaults on Unix.
- **The crate's errors**, with their kinds.
- **Paths as bytes**, as in the crate, so a path needn't be UTF-8.
- **Sets**: `is_match`, `matches_all` and `matches`.

## Quickstart

You need x86-64 Linux with AVX2, gcc, Python 3, [rustup](https://rustup.rs) and
[Bazelisk](https://bazel.build/install/bazelisk), installed as `bazel`. Rattle has no package manager and no binary
release, so its compiler is built from source first. That takes four to six hours, needs 32 GiB of memory, and has to
be done once. Rattle's
[README](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/README.md#building-from-source)
says more.

```bash
# Rattle, at the commit that this repository is proved with
git clone https://github.com/anthropics/rattle.git
git -C rattle checkout 3237c1496
(cd rattle/antt && rustup target add x86_64-unknown-linux-musl)
(cd rattle/rattle && ./bootstrap.sh)

# This repository beside it: check every proof, and run the example
git clone https://github.com/jiayaoqijia/globset-rattle.git
cd globset-rattle
bazel build //...
bazel run //example

# Write the test cases with the Rust crate, and replay them with the proved program
mkdir -p tests/vectors
(cd tests/oracle && cargo run --release -- ../vectors/globset.txt 40000)
bazel run //tests/vector_test -- $PWD/tests/vectors/globset.txt
```

The first build took about twenty minutes on a shared machine with 32 cores, most of it for the proofs of Rattle's
standard library.

### In your own project

Add both modules to your `MODULE.bazel`, with the paths of your checkouts:

```starlark
bazel_dep(name = "rattle")
local_path_override(module_name = "rattle", path = "../rattle/rattle")

bazel_dep(name = "globset_rattle")
local_path_override(module_name = "globset_rattle", path = "../globset-rattle")
```

and depend on the library in your `BUILD.bazel`:

```starlark
load("@rattle//bazel:rules.bzl", "rattle_binary")

rattle_binary(
    name = "app",
    deps = [
        "@rattle//library/std",
        "@globset_rattle//globset",
    ],
)
```

## Formal verification

`bazel build` checks the proof of every contract, and makes no executable if one fails. The contracts rest on a
definition in [`globset/specs`](globset/specs) of what each token matches. This is its core:

```
-- Whether a token matches the bytes `a`, with the options `case_insensitive` and `literal_separator`
piece ci sep (Byte c) a = one ci sep (Byte c) a            -- this byte, or its other case
piece ci sep Any a = one ci sep Any a                      -- one byte, not `/` with literal_separator
piece ci sep (Class negated ranges) a = one ci sep (Class negated ranges) a
piece ci sep Star a = all_allowed sep a                    -- any bytes, none `/` with literal_separator
piece ci sep RecPrefix a = eqb (length a) 0 || ends_slash a        -- `**/` at the start
piece ci sep RecSuffix a = starts_slash a                          -- `/**` at the end
piece ci sep RecAny a = starts_slash a && ends_slash a             -- `/**/`
piece ci sep All a = true                                          -- a whole glob `**`

-- The tokens match `s` from place `i` to the end: the first matches the `m` bytes from `i`, the others the rest
matches ci sep [] s i = eqb i (length s)
matches ci sep (t ∷ ts) s i = any_up_to (length s - i) (λ m. piece ci sep t (slice s i m) && matches ci sep ts s (i + m))
```

```mermaid
flowchart LR
    src["<b>globset/src</b><br/>code with contracts"] --> rattle["<b>rattle</b><br/>the compiler"]
    specs["<b>globset/specs</b><br/>what a glob matches"] --> rattle
    rattle --> goals["proof goals"]
    goals --> antt{"<b>AnTT</b><br/>the proof checker"}
    proofs["<b>globset/proofs</b><br/>answers to the goals"] --> antt
    antt -- "each goal is proved" --> exe["x86-64 executable"]
    antt -- "a goal is open" --> stop["no executable"]
    classDef good fill:#d3f9d8,stroke:#2b8a3e,color:#1b1b1b
    classDef bad fill:#ffe3e3,stroke:#c92a2a,color:#1b1b1b
    class exe good
    class stop bad
```

### What is proved

| Function | Its contract |
|:--|:--|
| `GlobSetBuilder::new()`, `GlobSet::empty()` | No globs: `result.globs ≡ []` |
| `GlobSetBuilder::add(glob)` | `self.new.globs ≡ self.old.globs ++ [ glob ]`: the old globs, then the new one |
| `GlobSetBuilder::build()` | Always Ok, with the builder's globs: `(set : GlobSet) × (result ≡ Ok set) × (set.globs ≡ self.globs)` |
| `GlobSet::len()`, `is_empty()` | `length self.globs`, and whether it is 0 |
| `GlobOptions::default()`, `GlobBuilder::new(glob)` | The crate's options on Unix: only `backslash_escape` is on. The builder has the text `glob` |
| `GlobBuilder::case_insensitive(yes)` and the other four options | The same text, and the options with that one set to `yes` |
| `GlobBuilder::build()`, `Glob::new(glob)` | A glob that it gives has the builder's text and options. When it gives an error is tested only |
| `Glob::is_match(path)`, `is_match_bytes` | `result ≡ glob_matches self path`: one of the glob's sequences of tokens matches the whole path |
| `GlobSet::is_match`, `is_match_bytes` | `result ≡ any_glob self.globs path` |
| `GlobSet::matches_all`, `matches_all_bytes` | `result ≡ all_match self.globs path` |
| `GlobSet::matches`, `matches_bytes` | `result ≡ matching self.globs path 0`: the places of the globs that match, in order |
| Inside: each strategy, such as `test_star` for `pre*post` | Its comparison of bytes is the definition's answer, for paths of every length |
| Inside: `GlobSet`'s fields | The invariant `Indexed globs buckets rest`: a glob that matches a path is in `rest` or in the bucket of the path's last byte |

Everything in the library ends, and nothing panics or overflows, for every input.

The clone of a glob that `build` makes is proved equal to it, from the `Clone` that Rattle derives for `Glob`, so the
set's globs are the builder's globs themselves. [`example`](example/src/main.rt) builds a set of two globs and proves,
with no lemma of its own, that it matches a path exactly when one of the two does.

### What the proofs rest on

> [!NOTE]
> Formal verification is never absolute. It moves the trust from the code to a smaller set of things.

- **The definitions and the contracts.** A proof shows that the code does what they say, not that they say what you
  want. They are the part to review: the contracts in [`globset/src`](globset/src), and the definitions above.
- **The parser.** It is tested against the crate, and not proved, so a proof here says what a glob's tokens match, and
  not that they are the tokens the crate would make.
- **Rattle.** The proof is as good as AnTT's checker, the front end that reads the source, the contracts of the standard
  library, and the model of the processor and of Linux. Rattle's [threat
  model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
  lists these, with the holes that are known.
- **The whole program.** Rattle gives its guarantee to an executable, and the contracts of a library hold in one that
  it has verified. [`tests/vector_test`](tests/vector_test) is such a program.

The proofs say nothing about how long a call takes. A program can still end because it has no stack or heap left.

[SOUNDNESS.md](SOUNDNESS.md) has the whole list.

## What it took

Lines, without comments and blank ones:

| Code | Contracts and specification | Proofs |
|--:|--:|--:|
| 1,178 | 212 | 1,411 |

Most of the proofs are laws that turn each kind of token into one pass over the path, from its end back to its start:
that `*` at a place is the answer there or `*` one place on, that `**/` is the answer there or a later `/` with the
answer after it, and so on. With those, the loop of the matcher follows in one step for every kind.

The strategies took the next largest part: for each shape, a lemma that the definition of a match comes down to a
comparison of bytes at the start or the end of the path. `*.rs`, for one, matches when the path ends with `.rs`,
since with `literal_separator` off `*` takes any bytes. The index of a set needed the fact that a sequence whose last
token is a byte matches only paths that end with that byte.

## Design

```mermaid
flowchart LR
    g["glob text"] --> p["<b>parse</b><br/>the crate's tokens, groups kept flat"]
    p --> c["<b>compile</b><br/>bytes, byte classes, groups expanded"]
    c --> seqs["sequences of tokens"]
    seqs --> f{"<b>a strategy fits?</b><br/>literal, **/name, *.ext,<br/>pre*post, dir/**"}
    path["path bytes"] --> f
    f -- yes --> cmp["<b>compare bytes</b><br/>at the start or the end"]
    f -- no --> m["<b>match</b><br/>one pass per token,<br/>from the end of the path"]
    cmp --> ans["yes or no"]
    m --> ans
    ans --> set["<b>GlobSet</b><br/>index by the last byte,<br/>is_match, matches_all, matches"]
    classDef step fill:#d0ebff,stroke:#1971c2,color:#1b1b1b
    classDef done fill:#d3f9d8,stroke:#2b8a3e,color:#1b1b1b
    class p,c,m,cmp,f step
    class ans,set done
```

**The crate** turns a glob into a regular expression over bytes and hands it to `regex-automata`. This port follows that
expression piece by piece: a literal becomes its UTF-8 bytes, a class becomes byte ranges as the expression writes them,
and with `case_insensitive` an ASCII letter matches in either case.

**Groups of alternatives** are expanded, so `{a,b}/{c,d}` becomes four sequences. That keeps each sequence simple to
match and to prove. A glob whose sequences would hold more than 65,536 tokens in all is refused.

**The strategies** are the crate's. When compiled, the crate sorts each glob by its shape, and so does this port, for
each sequence of tokens: a sequence of single bytes is a literal path; `**/` then bytes is a file name, which the path
must end with after a `/` or as a whole; `**/*` then bytes, and `*` between two runs of bytes, are an ending, or a start
and an ending, when `literal_separator` is off; bytes then `/**` are a start, which a `/` must follow. Each is a
comparison of bytes, and each is proved to give the answer of the definition. A sequence of another shape first has to
start with its leading bytes and hold its first inner run of bytes somewhere, which is proved necessary, and then goes
to the general matcher.

**The general matcher** keeps, for each place in the path, whether the tokens from the current one on match the rest of the
path. It takes the tokens from the last to the first, and each token is one pass from the end of the path to its start.
The time is in proportion to the number of tokens times the length of the path, so no glob makes it slow the way
backtracking can.

**A set** keeps an index, as the crate does with its tables of extensions and of names: each glob whose sequences all
end with a byte goes in the bucket of that byte, and the others in a list. `matches` tries the list and the one bucket
of the path's last byte, and marks a row of hits. The set holds, as a proved invariant, that every glob that matches a
path is in the list or in that bucket, so the row is the answer. `is_match` and `matches_all` try each glob in turn,
each by its strategy.

## API

| Part | Available |
|:--|:--|
| Building | `Glob::new`, `GlobBuilder::new` with `case_insensitive`, `literal_separator`, `backslash_escape`, `empty_alternates`, `allow_unclosed_class` and `build` |
| A glob | `glob`, `is_match`, `is_match_bytes`, and the public fields `opts` and `seqs` |
| Sets | `GlobSetBuilder::new`, `add`, `build`; `GlobSet::empty`, `len`, `is_empty`, `is_match`, `matches_all`, `matches`, each also for bytes |
| Errors | `Error` with `glob` and `kind`, and `message()`; `ErrorKind` with the crate's kinds and `TooManyAlternatives` |

### What is missing

- `GlobMatcher` and `compile_matcher`: a `Glob` matches by itself.
- `Candidate`: give the path as `&str` or as bytes. On Unix the crate does nothing else to it.
- `Glob::regex`, `Display` of a glob, `matches_into`, `matches_candidate` and the other forms with a candidate.
- The options set through `&mut`: here `GlobBuilder` takes and gives back `self`, and `GlobSetBuilder::add` returns
  nothing.
- serde, `log`, and Windows, where the crate turns `\` into `/`.
- Of the crate's strategies, its prefilter by Aho-Corasick for globs that need a literal inside, its `RegexSet` for
  the others, and its cache of regular expressions. Its tables are here as one index by the last byte.

## Use it with an AI model

[`skills/globset-rattle`](skills/globset-rattle/SKILL.md) is a skill for Claude Code and other tools that read [Agent
Skills](https://agentskills.io). It tells the model how to add the library to a project, what each function promises,
and how to use that in a proof. In Claude Code:

```
/plugin marketplace add jiayaoqijia/globset-rattle
/plugin install globset-rattle@globset-rattle
```

Or copy the folder into your tool's folder of skills:

```bash
cp -r skills/globset-rattle ~/.claude/skills/
```

Then ask for what you need, for example:

> Copy every file that no glob of the ignore list matches, and prove that nothing the list matches gets copied.

Rattle's own [two skills](https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56/skills)
help with the language and its proofs, so install them too.

## Layout

| Folder | Contents |
|:--|:--|
| [`globset/src`](globset/src) | The code, with its contracts |
| [`globset/specs`](globset/specs) | The definitions: what a token, a glob and a set match |
| [`globset/proofs`](globset/proofs) | The proofs, with the law for each kind of token |
| [`example`](example) | A small program with a contract and its proof, to start from |
| [`skills`](skills) | The [skill for AI models](#use-it-with-an-ai-model) |
| [`tests/oracle`](tests/oracle) | A Rust program that writes test cases with the Rust crate |
| [`tests/vector_test`](tests/vector_test) | The proved program that replays them |
| [`bench`](bench) | The benchmarks, here and in Rust |

## Tests

The proved program replays 40,000 cases, and compares each with what the Rust crate 0.4.22 gave:

- 30,000 random globs with random options, made of pieces such as `**/`, `[!a-c]`, `[[:digit:]]`, `[é-ü]`, `{a,{b,c}}`,
  `\*` and unbalanced brackets. 6,097 of them are refused, and the kind of error is compared, with the ends of a range
  that is the wrong way round. For each of the others, one to six paths are matched with `is_match`, some made from the glob's own text
  and some at random, a few with a byte that is not UTF-8.
- 10,000 sets of up to six globs, each with one to six paths, comparing `is_match`, `matches_all` and `matches`.

The [quickstart](#quickstart) has the commands.

<details>
<summary><b>Thirty-eight planted bugs: the build refused the thirty-six in proved parts, and the tests found the other two</b></summary>

A contract can be proved and still say too little. As a check on that, these bugs were planted one at a time, and the
build refused each of them:

- a class range leaves out its low end
- the other case of a letter is one off
- with `literal_separator`, `?` refuses `.` instead of `/`
- with `literal_separator`, a negated class takes `/`
- `*` takes `/` with `literal_separator`
- `/**` at the end doesn't need its `/`
- `**/` at the start can't be empty
- any byte counts as a `/` for `**/`
- `**/` as the last token matches nothing
- the end of the path is also taken one place early
- a glob tries only its first sequence of tokens
- `case_insensitive` is passed where `literal_separator` should be
- `GlobSet::matches` gives each place one too high
- `GlobSet::matches_all` says yes at the first glob that doesn't match
- `GlobSet::is_match` says yes when no glob matches
- a literal path also matches a longer path
- `dir/**` takes `dir.x`
- `**/name` follows any byte but `/`
- `**/*.ext` looks for the ending at the start of the path
- `pre*post` refuses a path where `*` takes nothing
- a literal path is answered the wrong way round
- the comparison of a literal takes two bytes of the path for each token
- the search for an inner literal tries every other place
- the leading literal of a general sequence is looked for one byte late
- the index puts a glob in the bucket of the byte after its last one
- the index puts every glob that ends with a byte in the bucket of byte 0
- the last byte of a path is taken from its start
- the bucket of byte 255 is never looked at
- `GlobSetBuilder::add` does nothing
- `GlobSetBuilder::build` drops the last glob
- `GlobSetBuilder::build` always gives an error
- `GlobSet::len` counts one too many
- `GlobSet::is_empty` is the wrong way round
- `GlobBuilder::case_insensitive` sets the other value
- `GlobBuilder::build` gives the glob the default options instead of the builder's
- `GlobOptions::default` turns `backslash_escape` off

The build accepts two bugs in parts that no contract speaks of, and the vector test finds each: the parser reads `?` as
`*` (375 cases fail), and a class range from a character outside ASCII ends one byte short (91 fail).

</details>

## Benchmarks

One call, the best of 45 runs, and the lower the better. `Rust` is `globset` 0.4.22, compiled by rustc 1.97 with LTO.
Rattle always assumes a processor with AVX2, and the last column lets rustc assume it too. The paths are like those of
a source tree, such as `src/parse/file_17.rs`, and the 16 globs are like those of an ignore file.

| Call | This crate | Rust | Rust with AVX2 |
|:--|--:|--:|--:|
| Build a set of 16 globs | **22.9 µs** | 266 µs | 263 µs |
| `*.rs` on 1,000 paths | **29.2 µs** | 54.0 µs | 51.9 µs |
| `**/*.{c,h}` on 1,000 paths | **41.5 µs** | 101 µs | 96.8 µs |
| `matches` of 16 globs on 1,000 paths | 483 µs | 388 µs | **380 µs** |

This was a shared cloud machine with 32 cores, which others were using at the time, so small differences mean little.
Both sort a glob by its shape and match the simple shapes by comparing bytes, so a single glob such as `*.rs` costs
about the same; here it is a little less, since a match needs no candidate to be made of the path. The 16 globs hold
some of no simple shape, such as `src/**/mod.rs` and `**/.git/**`, which the crate matches with one automaton for all
of them and this port with a pass over the path for each of their tokens. That gives most of the time of `matches`.
This port builds faster because it makes no automaton. `bazel run //bench` and `cargo run --release` in `bench/rust` time
the same source.

## FAQ

### Is a glob's meaning here the crate's?

The tests say so for 40,000 cases. The proof says what the tokens of a glob match; that the parser makes the tokens the
crate would make is tested, not proved.

### Can a glob make matching slow?

Not in the way of backtracking. Matching takes time in proportion to the tokens times the length of the path, so a long
glob against a long path takes long: 8,192 tokens and a path of 16,384 bytes took 0.7 s. Compiling a glob takes time that grows
with the square of its length. Groups of alternatives multiply the
sequences, and a glob is refused when they would hold more than 65,536 tokens.

### Is it ready for production?

No. Rattle is a research preview, and this code has had no security audit and has no users yet.

### Can I use it from Rust or C?

No. Rattle looks like Rust, but it's a language of its own, and there is no C interface. Use `globset` there.

### Do I have to read the proofs?

No. Each build checks them, and refuses a proof with a hole or with an axiom that the build file doesn't list. None
is listed here. Read the contracts in `src` and the definitions in `specs`.

### What happens if I change the code?

The build fails until the proofs fit again. `bazel run //globset:globset.dev` is faster than a build and lists the goals
that are open, but it gives no verdict.

### Why is there no CI badge?

There is no CI. Checking the proofs needs a large machine, so each version is built and tested on a Linux machine
before it is pushed.

## Security

Nobody has audited this code. If you think that you have found a security bug, please report it
[privately](https://github.com/jiayaoqijia/globset-rattle/security/advisories/new), and not in a public issue.
[SECURITY.md](SECURITY.md) says what counts as one. A contract that is proved but says the wrong thing does.

## Contributing

Issues and pull requests are welcome. [CONTRIBUTING.md](CONTRIBUTING.md) says what a change needs.

## License and credits

globset-rattle is free software under the [GNU General Public License, version 3](LICENSE). You may use, study, change
and share it. If you distribute a program that contains it, that program has to be under a compatible license, with its
source.

The syntax, the options, the errors and the interface follow
[`globset`](https://github.com/BurntSushi/ripgrep/tree/master/crates/globset) by Andrew Gallant and others, which is
under the [MIT](licenses/globset/LICENSE-MIT) license or the [Unlicense](licenses/globset/UNLICENSE).
[THIRD_PARTY.md](THIRD_PARTY.md) says what comes from where.

The layout of this page follows [mlkem-native](https://github.com/pq-code-package/mlkem-native) and
[ETH2030](https://github.com/alt-research/eth2030).
