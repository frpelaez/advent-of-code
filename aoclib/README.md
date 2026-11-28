# aoclib

Small, dependency-free input readers for Advent of Code binaries.

Add this crate to a solutions package:

```toml
[dependencies]
aoclib = { path = "../aoclib" }
```

The path is relative to the solutions package. Each reader accepts any path-like
value and returns `std::io::Result`, so it works with `?` in `main`:

```rust
use aoclib::{input, read_blocks, read_digit_grid, read_lines};

fn main() -> std::io::Result<()> {
    let lines = read_lines(input!(day01))?;
    let groups = read_blocks(input!(day02))?;
    let heights = read_digit_grid(input!(day03))?;
    println!("{} lines, {} groups, {} rows", lines.len(), groups.len(), heights.len());
    Ok(())
}
```

| Reader | Result | Useful for |
| --- | --- | --- |
| `read_text(path)` | `String` | A whole input file |
| `read_lines(path)` | `Vec<String>` | One record per line; keeps blank lines and spaces |
| `read_blocks(path)` | `Vec<Vec<String>>` | Groups separated by blank lines |
| `read_grid(path)` | `Vec<Vec<char>>` | Rectangular character maps |
| `read_digit_grid(path)` | `Vec<Vec<u8>>` | Rectangular maps of `0`–`9` |
| `read_parsed_lines::<T>(path)` | `Vec<T>` | One parsed value per nonblank line |
| `read_delimited::<T>(path, ',')` | `Vec<T>` | Comma-separated or similar values |

`input!(day01)` produces the absolute path to `inputs/day01.txt` in the
solutions crate, regardless of the directory from which you run the binary.

Grid readers reject uneven row widths. Parse and grid errors have kind
`InvalidData` and include the line, field, or grid position where possible.
