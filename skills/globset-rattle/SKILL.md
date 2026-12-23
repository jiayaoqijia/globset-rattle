---
name: globset-rattle
description: "Use globset-rattle, a proved glob matcher for Rattle. Use when Rattle code (.rt files) matches paths against globs such as *.rs, **/*.{c,h} or [!.]*, one glob or a set of them, when porting Rust code that uses the `globset` crate, or when a proof has to say which paths a glob accepts."
license: GPL-3.0-only
---

# globset-rattle

Globs as in the Rust crate `globset` 0.4.22: `*`, `?`, `**`, classes with ranges, negation and POSIX names, groups of
alternatives, escapes, and the crate's five options. Paths are bytes, as in the crate. The contracts are proved: a
glob matches a path exactly when the definition of its tokens says so.

## Set up

Rattle builds on x86-64 Linux only. On another system, work in a Linux machine that has a built checkout of
[Rattle](https://github.com/anthropics/rattle). This library is proved with Rattle's commit `3237c1496`.

1. Look for a checkout of `globset-rattle`. If there is none, clone `https://github.com/jiayaoqijia/globset-rattle.git`
   beside the project.
2. Add this to the project's `MODULE.bazel`, with the real paths. Every module has to use the same `rattle`.

   ```starlark
   bazel_dep(name = "rattle")
   local_path_override(module_name = "rattle", path = "../rattle/rattle")

   bazel_dep(name = "globset_rattle")
   local_path_override(module_name = "globset_rattle", path = "../globset-rattle")
   ```

3. Add `"@globset_rattle//globset"` to the `deps` of the target in `BUILD.bazel`, beside `"@rattle//library/std"`.

[`example`](../../example) is a whole program with a contract and its proof. Copy from it, since every build of the
library checks it.

## Call it

```rattle
use globset::{Glob, GlobBuilder, GlobSet, GlobSetBuilder};

let rust = Glob::new("*.rs").unwrap();
rust.is_match("src/main.rs");                                    // true: `*` matches `/` by default
let top = GlobBuilder::new("*.rs").literal_separator(true).build().unwrap();
top.is_match("src/main.rs");                                     // false

let mut b = GlobSetBuilder::new();
b.add(Glob::new("**/*.{c,h}").unwrap());
b.add(Glob::new("target/**").unwrap());
let set = b.build().unwrap();
set.matches("src/util.h");                                       // [0]
set.is_match("README.md");                                       // false
```

- **The builder's options take `self` and give it back**, so calls chain as in the crate, but a builder in a variable is
  written `let b = b.case_insensitive(true);`.
- **`GlobSetBuilder::add` returns nothing**, so it doesn't chain.
- **There is no `GlobMatcher`**: `Glob` has `is_match` itself. There is no `Candidate` either: use `is_match_bytes`.
- **Errors** have the crate's kinds, and `message()` for the text. A glob whose groups expand to more than 65,536
  tokens is refused with `TooManyAlternatives`, which the crate doesn't have.
- `case_insensitive` folds ASCII letters only, as in the crate, which matches bytes.

## Prove with it

`Rattle.globset.specs` has the definitions.

| Word | Meaning |
|:--|:--|
| `piece ci sep t a` | Whether token `t` matches the bytes `a`, with the options `case_insensitive` and `literal_separator` |
| `matches ci sep ts s i` | Whether the tokens match the bytes of `s` from place `i` to the end |
| `glob_matches g s` | Whether one of the glob's sequences of tokens matches the whole path `s` |
| `any_glob gs s`, `all_match gs s`, `matching gs s 0` | Some glob matches, every one does, and the places of those that do |

| After | The fact is |
|:--|:--|
| `g.is_match(p)`, `g.is_match_bytes(p)` | `.ensures.value : result ≡ glob_matches g.now p.now` |
| `set.is_match(p)` | `result ≡ any_glob set.now.globs p.now` |
| `set.matches_all(p)` | `result ≡ all_match set.now.globs p.now` |
| `set.matches(p)` | `result ≡ matching set.now.globs p.now 0` |
| `GlobSetBuilder::new()`, `GlobSet::empty()` | `result.globs ≡ []` |
| `b.add(g)` | `b.new.globs ≡ b.old.globs ++ [ g ]` |
| `b.build()` | `(set : types.GlobSet) × (result ≡ Ok set) × (set.globs ≡ b.now.globs)`: always Ok |
| `set.len()`, `set.is_empty()` | `result ≡ length set.now.globs`, `result ≡ eqb (length set.now.globs) 0` |
| `GlobBuilder::new(t)`, `GlobOptions::default()` | The text `t`, and `IsDefault` options: only `backslash_escape` on |
| `GlobBuilder::case_insensitive(yes)` and the other options | `result.opts ≡ record self.opts { case_insensitive = yes }`, same text |
| `GlobBuilder::build()`, `Glob::new(t)` | `(g : types.Glob) → result ≡ Ok g → (g.glob ≡ …) × …`: the builder's text and options |

What a glob's tokens are, and when `Glob::new` gives an error, is not proved: the parser is tested against the crate.
So a proof can rely on a match being exactly what the tokens say, and on a set that it built having exactly the globs
it added, in order. [`example`](../../example/src/main.rt) has `either`, which builds a set of two globs and proves
that it matches when one of them does.

## Check your work

- `bazel run //PACKAGE:NAME.dev` lists open goals in seconds to minutes, but gives no verdict. Only `bazel build` with
  exit status 0 does.
- The first build also checks Rattle's standard library, which takes several minutes on 8 cores.
- If a goal stays open, strengthen an invariant or add a lemma. Don't weaken a contract, and don't use `unproved`,
  `proved = False` or an axiom, because then the proof says nothing.
- Rattle's own `rattle` and `antt` skills explain contracts, invariants and tactics.

## License

The library is under GPL-3.0. Tell the user if their project isn't under a compatible license, because a program that
contains the library can then not be distributed.
