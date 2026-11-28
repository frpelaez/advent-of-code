# Advent of Code

A Cargo workspace for Advent of Code solutions and their shared input library.

```text
aoc/
├── aoclib/       # shared input readers and the input! macro
└── aoc-2026/     # one binary per day in src/bin/
```

Put personal puzzle inputs in `aoc-2026/inputs/day01.txt`, etc. The `inputs`
directory is ignored by Git.

From the repository root:

```sh
cargo run -p aoc-2026 --bin day01
cargo test --workspace
```

See [aoclib/README.md](aoclib/README.md) for the available input readers.
