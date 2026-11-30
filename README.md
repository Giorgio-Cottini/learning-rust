# learning-rust

![Rust](https://img.shields.io/badge/language-Rust-b7410e?logo=rust)
![Book](https://img.shields.io/badge/The%20Book-0%2F21-informational)
![Rustlings](https://img.shields.io/badge/Rustlings-0%25-informational)
![Compiler errors met](https://img.shields.io/badge/compiler%20errors%20met-0-critical)

I learn Rust in public. This repository holds my code, my log, and every compiler error that
stopped me.

## The rule

No AI writes Rust in this repository. I type every line of Rust here by hand. A bug in this
repository is my bug, and a fix is my fix.

## What I intend to learn

| Stage | Goal | Done when |
| --- | --- | --- |
| 1. Fundamentals | Ownership, borrowing, lifetimes, structs, enums, pattern matching | The Book chapters 1 to 10 are done, and Rustlings passes |
| 2. Idiomatic Rust | Error handling, traits, generics, iterators, closures, tests | I finish the `minigrep` project of chapter 12 with no help |
| 3. Systems | Smart pointers, concurrency, async | The Book chapters 15 to 17 are done |
| 4. Build | A tool of my own, from `cargo new` to a release | A tagged release that someone else can install |

## Roadmap

### The Rust Programming Language

- [ ] 1. Getting started
- [ ] 2. Programming a guessing game
- [ ] 3. Common programming concepts
- [ ] 4. Understanding ownership
- [ ] 5. Using structs
- [ ] 6. Enums and pattern matching
- [ ] 7. Packages, crates, and modules
- [ ] 8. Common collections
- [ ] 9. Error handling
- [ ] 10. Generic types, traits, and lifetimes
- [ ] 11. Writing automated tests
- [ ] 12. An I/O project: `minigrep`
- [ ] 13. Iterators and closures
- [ ] 14. More about Cargo and crates.io
- [ ] 15. Smart pointers
- [ ] 16. Fearless concurrency
- [ ] 17. Async and await
- [ ] 18. Object oriented features
- [ ] 19. Patterns and matching
- [ ] 20. Advanced features
- [ ] 21. Final project: a multithreaded web server

### Practice

- [ ] Rustlings, all exercises
- [ ] Exercism Rust track, 20 exercises
- [ ] One project of my own (stage 4)

## How I track progress

| Tracker | Where | What it records |
| --- | --- | --- |
| Badges | the top of this file | chapters done, Rustlings percent, compiler errors met |
| Roadmap | the checkboxes above | each chapter and practice goal |
| Log | [`LOG.md`](LOG.md) | one entry per study session: time, topic, what I understood, what I did not |
| Error dex | [`ERRORS.md`](ERRORS.md) | each `rustc` error code that I met, what it meant, and how I fixed it |
| Milestones | [git tags](../../tags) | one tag per finished chapter or project, so the tag list is the timeline |

A milestone tag has the form `mNN-<topic>`, for example `m04-ownership`. The tag `m00-start`
marks the first commit.

## Resources

| Resource | Use |
| --- | --- |
| [The Rust Programming Language](https://doc.rust-lang.org/book/) | the main path |
| [Rustlings](https://github.com/rust-lang/rustlings) | small exercises next to each chapter |
| [Rust by Example](https://doc.rust-lang.org/rust-by-example/) | a runnable example for each concept |
| [Exercism Rust track](https://exercism.org/tracks/rust) | practice problems with mentor feedback |
| [The standard library docs](https://doc.rust-lang.org/std/) | the reference |
| [`rustc --explain <code>`](https://doc.rust-lang.org/error_codes/error-index.html) | the long explanation of each error code |
| `cargo clippy` | lints that teach idiomatic Rust |
