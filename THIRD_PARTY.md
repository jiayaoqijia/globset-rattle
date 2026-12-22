# Third-party sources

What is new here is under the [GNU General Public License, version 3](LICENSE). This page lists what comes from
elsewhere, and whose terms still hold for it.

## The Rust crate `globset`

By Andrew Gallant and the crate's other authors, under the [MIT](licenses/globset/LICENSE-MIT) license or the
[Unlicense](licenses/globset/UNLICENSE), as [COPYING](licenses/globset/COPYING) says. This port takes it under the MIT
license.

| Files | Follow |
|:--|:--|
| `globset/src/parse.rt` | `src/glob.rs` of version 0.4.22: the parser, with its rules for `**`, classes, POSIX classes, groups, escapes and errors |
| `globset/src/compile.rt` | `src/glob.rs`: how tokens become a regular expression over bytes, which this port follows piece by piece, and the options of `GlobBuilder` |
| `globset/src/set.rt` | `src/lib.rs`: the interface of `GlobSet` and `GlobSetBuilder` |

The file headers say GPL-3.0-only, which covers what is new in them. The parts that follow the crate stay under its
MIT license as well, and are marked as changed by this list. The matcher in `globset/src/matcher.rt` is new; the crate
leaves matching to `regex-automata`.

`tests/oracle` and `bench/rust` depend on the crate, and `cargo` downloads it. No copy of it is in this repository.

## The random numbers of the tests

`tests/oracle/src/main.rs` has SplitMix64, by Sebastiano Vigna, which is in the public domain.

## Needed to build

[Rattle](https://github.com/anthropics/rattle) and its standard library are under the Apache License 2.0. They aren't
part of this repository, but a program that you build contains parts of them.
