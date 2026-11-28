//! Small input readers for Advent of Code solutions.
//!
//! All readers accept a path and return an [`std::io::Result`]. Parse failures
//! use [`std::io::ErrorKind::InvalidData`] so callers can use `?` directly.
use std::fmt::Display;
use std::fs;
use std::io::{self, BufRead, BufReader};
use std::path::Path;
use std::str::FromStr;

/// Return the absolute path to a day's input in the calling crate's `inputs` directory.
///
/// For example, `input!(day01)` expands to `<solutions crate>/inputs/day01.txt`.
/// The file is read at runtime by a reader such as [`read_lines`].
///
/// ```
/// let path = aoclib::input!(day01);
/// assert!(path.ends_with("/inputs/day01.txt"));
/// ```
#[macro_export]
macro_rules! input {
    ($day:ident) => {
        concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/inputs/",
            stringify!($day),
            ".txt"
        )
    };
}

/// Read a whole UTF-8 file, including its original line endings.
pub fn read_text(path: impl AsRef<Path>) -> io::Result<String> {
    fs::read_to_string(path)
}

/// Read lines without their line endings, preserving blank lines and spaces.
pub fn read_lines(path: impl AsRef<Path>) -> io::Result<Vec<String>> {
    BufReader::new(fs::File::open(path)?).lines().collect()
}

/// Read groups of lines separated by one or more blank or whitespace-only lines.
///
/// Separator lines are omitted. Spaces on other lines are preserved.
pub fn read_blocks(path: impl AsRef<Path>) -> io::Result<Vec<Vec<String>>> {
    let mut blocks = Vec::new();
    let mut block = Vec::new();

    for line in read_lines(path)? {
        if line.trim().is_empty() {
            if !block.is_empty() {
                blocks.push(std::mem::take(&mut block));
            }
        } else {
            block.push(line);
        }
    }
    if !block.is_empty() {
        blocks.push(block);
    }
    Ok(blocks)
}

/// Read a rectangular grid of Unicode characters.
///
/// Rows have equal numbers of characters. An empty file produces an empty grid.
pub fn read_grid(path: impl AsRef<Path>) -> io::Result<Vec<Vec<char>>> {
    let rows = read_lines(path)?;
    let grid: Vec<Vec<char>> = rows.iter().map(|line| line.chars().collect()).collect();
    check_widths(&grid)?;
    Ok(grid)
}

/// Read a rectangular grid of ASCII digits as `u8` values.
pub fn read_digit_grid(path: impl AsRef<Path>) -> io::Result<Vec<Vec<u8>>> {
    let mut grid = Vec::new();
    for (row, line) in read_lines(path)?.into_iter().enumerate() {
        let mut digits = Vec::new();
        for (column, character) in line.chars().enumerate() {
            let digit = character
                .to_digit(10)
                .filter(|_| character.is_ascii_digit())
                .ok_or_else(|| {
                    invalid_data(format!(
                        "invalid digit at row {}, column {}: {character:?}",
                        row + 1,
                        column + 1
                    ))
                })?;
            digits.push(digit as u8);
        }
        grid.push(digits);
    }
    check_widths(&grid)?;
    Ok(grid)
}

/// Parse one value per nonblank line, trimming surrounding whitespace.
///
/// The error includes the 1-based line number of an invalid value.
pub fn read_parsed_lines<T>(path: impl AsRef<Path>) -> io::Result<Vec<T>>
where
    T: FromStr,
    T::Err: Display,
{
    read_lines(path)?
        .into_iter()
        .enumerate()
        .filter_map(|(index, line)| {
            let value = line.trim().to_owned();
            (!value.is_empty()).then_some((index + 1, value))
        })
        .map(|(line, value)| {
            value
                .parse()
                .map_err(|error| invalid_data(format!("invalid value on line {line}: {error}")))
        })
        .collect()
}

/// Parse values separated by `delimiter` (for example, comma-separated integers).
///
/// Whitespace around values is ignored. Empty values are reported as errors.
pub fn read_delimited<T>(path: impl AsRef<Path>, delimiter: char) -> io::Result<Vec<T>>
where
    T: FromStr,
    T::Err: Display,
{
    let input = read_text(path)?;
    if input.trim().is_empty() {
        return Ok(Vec::new());
    }
    input
        .split(delimiter)
        .enumerate()
        .map(|(index, field)| {
            let value = field.trim();
            if value.is_empty() {
                return Err(invalid_data(format!("empty value at field {}", index + 1)));
            }
            value.parse().map_err(|error| {
                invalid_data(format!("invalid value at field {}: {error}", index + 1))
            })
        })
        .collect()
}

fn check_widths<T>(grid: &[Vec<T>]) -> io::Result<()> {
    if let Some(first) = grid.first() {
        for (index, row) in grid.iter().enumerate().skip(1) {
            if row.len() != first.len() {
                return Err(invalid_data(format!(
                    "row {} has width {}, expected {}",
                    index + 1,
                    row.len(),
                    first.len()
                )));
            }
        }
    }
    Ok(())
}

fn invalid_data(message: String) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, message)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};

    static NEXT_FILE: AtomicUsize = AtomicUsize::new(0);

    struct InputFile(std::path::PathBuf);

    impl InputFile {
        fn new(contents: &str) -> Self {
            let id = NEXT_FILE.fetch_add(1, Ordering::Relaxed);
            let path = std::env::temp_dir().join(format!("aoclib-{}-{id}.txt", std::process::id()));
            fs::write(&path, contents).unwrap();
            Self(path)
        }
    }

    impl Drop for InputFile {
        fn drop(&mut self) {
            fs::remove_file(&self.0).unwrap();
        }
    }

    #[test]
    fn reads_text_lines_and_blocks() {
        let file = InputFile::new("  a \r\nb\r\n\r\n \t\r\nc\r\n");
        assert_eq!(read_text(&file.0).unwrap(), "  a \r\nb\r\n\r\n \t\r\nc\r\n");
        assert_eq!(read_lines(&file.0).unwrap(), ["  a ", "b", "", " \t", "c"]);
        assert_eq!(
            read_blocks(&file.0).unwrap(),
            [vec!["  a ", "b"], vec!["c"]]
        );
    }

    #[test]
    fn reads_and_validates_grids() {
        let chars = InputFile::new("é#\n🙂.\n");
        assert_eq!(read_grid(&chars.0).unwrap(), [['é', '#'], ['🙂', '.']]);

        let digits = InputFile::new("012\n345\n");
        assert_eq!(read_digit_grid(&digits.0).unwrap(), [[0, 1, 2], [3, 4, 5]]);

        let uneven = InputFile::new("ab\nc\n");
        let error = read_grid(&uneven.0).unwrap_err();
        assert_eq!(error.kind(), io::ErrorKind::InvalidData);
        assert!(error.to_string().contains("row 2"));

        let invalid = InputFile::new("12\n3x\n");
        let error = read_digit_grid(&invalid.0).unwrap_err();
        assert!(error.to_string().contains("row 2, column 2"));
    }

    #[test]
    fn parses_line_and_delimited_values() {
        let lines = InputFile::new(" 12 \n\n-3\n");
        assert_eq!(read_parsed_lines::<i32>(&lines.0).unwrap(), [12, -3]);

        let invalid_line = InputFile::new("1\n\nx\n");
        let error = read_parsed_lines::<i32>(&invalid_line.0).unwrap_err();
        assert!(error.to_string().contains("line 3"));

        let csv = InputFile::new("1, 2,3\n");
        assert_eq!(read_delimited::<u32>(&csv.0, ',').unwrap(), [1, 2, 3]);

        let empty_field = InputFile::new("1,,3");
        let error = read_delimited::<String>(&empty_field.0, ',').unwrap_err();
        assert!(error.to_string().contains("field 2"));
    }
}
