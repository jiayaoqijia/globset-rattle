# What the proofs show

Rattle checks a proof about each program that it builds. This page says what the proofs here claim, what they rest on
and what they leave open. Rattle's own [threat
model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
has the details.

## What is proved

**A match means what the glob says.** [`globset/specs/Match.antt`](globset/specs/Match.antt) defines, for each kind of
token, which bytes it matches: a byte or its other case, one byte, `*` as any bytes without `/` when
`literal_separator` is on, a class of byte ranges, `**/`, `/**`, `/**/` and a whole `**`. A sequence of tokens matches a
path if its first token matches some first part of it and the others match the rest, and a glob matches if one of its
sequences does. `Glob::is_match` and `Glob::is_match_bytes` give exactly that answer, for every glob and every path,
which the contract `result ≡ glob_matches self path` says.

**The crate's strategies give the same answers.** Before the general matcher, a sequence of tokens is sorted by its
shape, as the crate sorts a glob: a literal path, `**/name`, `*.ext` and `**/*.ext`, `pre*post` and `dir/**`. For each
shape a lemma in [`globset/proofs/Fast.antt`](globset/proofs/Fast.antt) turns the definition of a match into a
comparison of bytes at the start or the end of the path, and the function that makes the comparison has that as its
contract. For other shapes, the leading bytes and the first inner run of bytes are looked for first, and it is proved
that a path without them can't match.

**The sets answer as their globs do.** `GlobSet::is_match` says whether some glob matches, `matches_all` whether every
one does, and `matches` gives the places of those that match, in order, as defined in
[`globset/specs/Sets.antt`](globset/specs/Sets.antt). `matches` looks only at the globs of one bucket, by the last
byte of the path, and at those of no bucket. Every `GlobSet` holds, as an invariant that the builder proves, that this
leaves out no glob that matches ([`globset/proofs/Index.antt`](globset/proofs/Index.antt)).

**A set has the globs of its builder.** `GlobSetBuilder::new` and `GlobSet::empty` have no globs, `add` puts the
glob after the others, and `build` always gives Ok with the builder's globs in the same order. `build` clones them, and
the clone is proved equal, from the `Clone` that Rattle derives for `Glob`. `len` and `is_empty` say how many there
are. So a caller can prove what a set that it built matches, as [`example`](example/src/main.rt) does.

**A glob has the text and options it was built with.** `GlobOptions::default` and `GlobBuilder::new` give the crate's
options on Unix, each option setter changes its one option, and a glob that `GlobBuilder::build` or `Glob::new` gives
has the builder's text and options. Which tokens it gets, and when the result is an error, are only tested.

**All of it ends, and nothing panics or overflows**, for every input, the parser included. The crate is total.

**Every program that Bazel builds here has no undefined behaviour, whatever its input.** Those are the ones in
`example`, `tests/vector_test` and `bench`. None reads or writes out of bounds, or uses freed or uninitialised memory.

- The proof covers a program with every crate below it, and with Rattle's standard library.
- It reaches down to the x86-64 executable.
- No crate here has `unsafe` code, calls foreign code, sets `proved = False`, lists modules as `unproved` or adds an
  axiom.

A program of yours that uses the library needs its own build, and gets its own proof.

## What is not proved

| Question | What there is instead |
|:--|:--|
| Does the parser read a glob as the crate does, and when does `Glob::new` give an error? | The vector test compares the errors and the matches of 30,000 random globs. The parser is proved not to panic |
| Are the tokens of a glob the crate's regular expression? | The same test. The translation of classes with characters outside ASCII into byte ranges follows the crate's text of the expression, and is tested |
| Does a set give the crate's answers? | The vector test, on 10,000 sets |
| Is it fast? | [Benchmarks](README.md#benchmarks), and nothing is proved. A glob that fits a strategy takes time in proportion to the length of its literal; others, the tokens times the length of the path |
| Can a program run out of memory? | Nothing. That ends the program, and the theorem allows it. Groups of alternatives are expanded, so a glob is refused above 65,536 tokens in all |

## What the proofs rest on

- **The definitions** in [`globset/specs`](globset/specs): what each token and each glob matches. They are the part to
  review against the crate's documentation.
- **The contracts.** A proof shows that the code does what they say, not that they say what you want.
- **AnTT**, which checks the proofs. It is new.
- **Rattle's front end**, which turns the source into the form that the proofs are about. It isn't proved correct, and
  is known to compile some programs wrongly. Such a program still gets its proof, but of something other than what the
  source says. The tests run a program that was proved, so they would show a wrong result.
- **The definitions of Rattle**: what that form means, the logic, and the contracts of the standard library.
- **The machine model**: an x86-64-v3 processor and Linux, as Rattle describes them.
- **The build**: Rattle's own executable, Bazel and its caches.

## Known problems

- Rattle is a research preview. Its authors list known holes, such as stale proof caches, and expect more.
- The proofs were checked with commit `3237c1496` of Rattle only, and on one kind of machine.

## Check it yourself

The [quickstart](README.md#quickstart) has the steps. Trust Bazel's exit status: `bazel build //...` ends with 0 only
if every proof was accepted. If any axiom was used, Rattle prints it and lists it in `NAME.verdict.axioms`. There
should be none.
