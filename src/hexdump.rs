use std::fs::File;
use std::io::{self, BufReader, Read, Write};
use std::path::Path;

pub const DEFAULT_WIDTH: usize = 16;
pub const MIN_WIDTH: usize = 1;
pub const MAX_WIDTH: usize = 64;

pub fn validate_width(width: usize) -> Result<(), String> {
    if (MIN_WIDTH..=MAX_WIDTH).contains(&width) {
        Ok(())
    } else {
        Err(format!(
            "width must be between {MIN_WIDTH} and {MAX_WIDTH} bytes"
        ))
    }
}

pub fn parse_width(raw: &str) -> Result<usize, String> {
    let width: usize = raw
        .parse()
        .map_err(|_| format!("invalid width: {raw}"))?;
    validate_width(width)?;
    Ok(width)
}

fn hex_column(chunk: &[u8], width: usize) -> String {
    let mut out = String::with_capacity(width * 3);
    for index in 0..width {
        if index < chunk.len() {
            out.push_str(&format!("{:02x}", chunk[index]));
        } else {
            out.push_str("  ");
        }
        if index + 1 < width {
            out.push(' ');
        }
    }
    out
}

fn ascii_column(chunk: &[u8], width: usize) -> String {
    let mut out = String::with_capacity(width);
    for index in 0..width {
        let byte = chunk.get(index).copied().unwrap_or(b' ');
        if (0x20..=0x7e).contains(&byte) {
            out.push(byte as char);
        } else if index < chunk.len() {
            out.push('.');
        } else {
            out.push(' ');
        }
    }
    out
}

pub fn format_line(offset: u64, chunk: &[u8], width: usize) -> String {
    debug_assert!(width >= MIN_WIDTH && width <= MAX_WIDTH);
    debug_assert!(chunk.len() <= width);
    format!(
        "{:08x}  {}  |{}|",
        offset,
        hex_column(chunk, width),
        ascii_column(chunk, width)
    )
}

pub fn dump_reader<R: Read, W: Write>(reader: R, width: usize, out: &mut W) -> io::Result<()> {
    validate_width(width)
        .map_err(|message| io::Error::new(io::ErrorKind::InvalidInput, message))?;
    let mut reader = BufReader::new(reader);
    let mut buffer = vec![0u8; width];
    let mut offset = 0u64;

    loop {
        let mut filled = 0usize;
        while filled < width {
            let read = reader.read(&mut buffer[filled..])?;
            if read == 0 {
                break;
            }
            filled += read;
        }

        if filled == 0 {
            break;
        }

        let line = format_line(offset, &buffer[..filled], width);
        writeln!(out, "{line}")?;
        offset += filled as u64;

        if filled < width {
            break;
        }
    }

    Ok(())
}

pub fn dump_path<W: Write>(path: &Path, width: usize, out: &mut W) -> io::Result<()> {
    let file = File::open(path)?;
    dump_reader(file, width, out)
}

#[cfg(test)]
mod tests {
    use super::{dump_reader, format_line, parse_width, DEFAULT_WIDTH, MAX_WIDTH, MIN_WIDTH};
    use std::io::{self, Cursor};

    #[test]
    fn parse_width_accepts_bounds() {
        assert_eq!(parse_width("1").unwrap(), MIN_WIDTH);
        assert_eq!(parse_width("64").unwrap(), MAX_WIDTH);
        assert_eq!(parse_width("16").unwrap(), DEFAULT_WIDTH);
    }

    #[test]
    fn parse_width_rejects_out_of_range() {
        assert!(parse_width("0").is_err());
        assert!(parse_width("65").is_err());
        assert!(parse_width("nope").is_err());
    }

    #[test]
    fn format_line_pads_short_chunk() {
        let line = format_line(0, b"hi", 4);
        assert!(line.starts_with("00000000  "));
        assert!(line.contains("68 69"));
        assert!(line.ends_with("|hi  |"));
    }

    #[test]
    fn format_line_replaces_non_printable() {
        let line = format_line(0x10, &[0x00, 0x1f, 0x20, 0x7e, 0x7f], 5);
        assert!(line.starts_with("00000010  "));
        assert!(line.contains("00 1f 20 7e 7f"));
        assert!(line.ends_with("|.. ~.|"));
    }

    #[test]
    fn dump_reader_emits_expected_offsets() {
        let mut out = Vec::new();
        dump_reader(Cursor::new(b"abcdef".to_vec()), 4, &mut out).unwrap();
        let text = String::from_utf8(out).unwrap();
        let lines: Vec<&str> = text.lines().collect();
        assert_eq!(lines.len(), 2);
        assert!(lines[0].starts_with("00000000  "));
        assert!(lines[1].starts_with("00000004  "));
    }

    #[test]
    fn dump_reader_handles_empty_input() {
        let mut out = Vec::new();
        dump_reader(Cursor::new(Vec::<u8>::new()), 8, &mut out).unwrap();
        assert!(out.is_empty());
    }

    #[test]
    fn dump_reader_rejects_zero_width() {
        let mut out = Vec::new();
        let error = dump_reader(Cursor::new(b"x"), 0, &mut out).unwrap_err();
        assert_eq!(error.kind(), io::ErrorKind::InvalidInput);
    }

    #[test]
    fn format_line_keeps_full_width_columns() {
        let line = format_line(0x1234, b"0123456789abcdef", 16);
        assert!(line.starts_with("00001234  "));
        assert!(line.contains("30 31 32 33 34 35 36 37 38 39 61 62 63 64 65 66"));
        assert!(line.ends_with("|0123456789abcdef|"));
    }
}
