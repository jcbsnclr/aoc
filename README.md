# `aoc` -- Advent of Code framework & solutions in Rust

## Progress
- [ ] AoC 2025
  - [ ] Day 01
    - [x] Part 1
  - [ ] Day 02
  - [ ] Day 03
  - [ ] Day 04
  - [ ] Day 05
  - [ ] Day 06
  - [ ] Day 07
  - [ ] Day 08
  - [ ] Day 09
  - [ ] Day 10
  - [ ] Day 11
  - [ ] Day 12
- [ ] AoC 2026 
  - [x] Day 01
  - [ ] Day 02
  - [ ] Day 03
  - [ ] Day 04
  - [ ] Day 05
  - [ ] Day 06
  - [ ] Day 07
  - [ ] Day 08
  - [ ] Day 09
  - [ ] Day 10
  - [ ] Day 11
  - [ ] Day 12

## AI Disclaimer
All of the problem solving and design/architecture has been my own, and the solutions to days I have implemented myself
by hand. I implemented the initial framework, however used AI to produce the CLI and to implement testing and
benchmarking.

## Building
```bash
cargo build --release
``` 

## Usage
```console
$ ./target/release/aoc --help
Advent of Code runner

Usage: aoc [OPTIONS] --input <DIR> <YEAR> [DAYS]

Arguments:
  <YEAR>  Puzzle year (e.g. 2025)
  [DAYS]  Day or inclusive range (e.g. 1 or 1-5)

Options:
  -i, --input <DIR>    Year input directory (e.g. input/25) [env: AOC_INPUT]
  -c, --case <NAME>    Comma-separated case names within each day directory (default: input; with --test, empty means all)
  -t, --test           Run test cases from the input directory
  -b, --bench          Benchmark parsing, part 1, part 2, and the total
  -m, --bench-ms <MS>  Benchmark budget per phase, in milliseconds [default: 200]
  -h, --help           Print help
  -V, --version        Print version
```
## Input Directory

```text
<year-dir>/                # passed via -i / AOC_INPUT; the name is arbitrary
│
├── 01/                    # day directory; zero-padded Day::DAY
│   ├── input.txt          # case "input"
│   ├── input.exp          # answers for input.txt
│   ├── example.txt        # case "example"
│   └── example.exp        # answers for example.txt
│
├── 02/
│   ├── input.txt
│   └── input.exp
│
└── ...                    # one directory per implemented day

A case is a *.txt file in a day directory. Case names are arbitrary:
"example" is only a common convention, not a special name. foo.txt is
the "foo" case and is selected with --case foo.

Each case's answers live in the same-stem .exp file (foo.txt -> foo.exp).
--test requires that .exp; a missing one counts as a failure.

<day dir>/example.exp:
  part1 = 123
  part = foo 

Without --case, a plain run uses the "input" case, while --test runs
every *.txt in the day directory.

The day directory is always <DD>, zero-padded. The year-dir name carries
no meaning: -i / AOC_INPUT picks the directory, and YEAR picks the
implementation.
```
