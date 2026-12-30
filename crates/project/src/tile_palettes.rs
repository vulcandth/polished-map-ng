//! Keep unrelated palette map assembly unchanged during tile attribute changes.
use crate::{ProjectError, codecs};
use std::path::Path;

fn row(line: &str) -> Option<(&str, &str, &str)> {
    if !line.starts_with([' ', '\t']) {
        return None;
    }
    let trimmed = line.trim_start();
    let rest = trimmed
        .strip_prefix("tilepal")?
        .strip_prefix(char::is_whitespace)?;
    // As in the decoder, ignore commas after the assembly comment marker.
    let comma = rest.split(';').next()?.find(',')?;
    let values = &rest[comma + 1..];
    let start = line.len() - values.len();
    let code = values.split(';').next()?.trim_end();
    Some((&line[..start], code, &values[code.len()..]))
}

fn gap(lines: &[&str], i: usize) -> bool {
    i + 2 < lines.len()
        && matches!(lines[i].trim(), "rept 16" | "rept 32")
        && lines[i + 1].trim() == "db $ff"
        && lines[i + 2].trim() == "endr"
}

pub(crate) fn encode(
    path: &Path,
    original: &str,
    canonical: &str,
) -> Result<Vec<u8>, ProjectError> {
    let old = codecs::parse_palette_map(original).map_err(|e| ProjectError::codec(path, e))?;
    let new = codecs::parse_palette_map(canonical).map_err(|e| ProjectError::codec(path, e))?;
    let newline = if original.contains("\r\n") {
        "\r\n"
    } else {
        "\n"
    };
    let names: Vec<_> = canonical
        .lines()
        .filter_map(row)
        .flat_map(|(_, values, _)| values.split(',').map(str::trim))
        .collect();
    let lines: Vec<_> = original.split_inclusive('\n').collect();
    let first = lines
        .iter()
        .position(|line| row(line).is_some())
        .ok_or_else(|| ProjectError::Format {
            path: path.into(),
            message: "palette table has no tilepal rows".into(),
        })?;
    let last = lines.iter().rposition(|line| row(line).is_some()).unwrap();
    let mut end = last + 1;
    let mut after = end;
    while after < lines.len() && lines[after].trim().is_empty() {
        after += 1;
    }
    if gap(&lines, after) {
        end = after + 3;
    }
    let old_gaps = (first..end).filter(|&i| gap(&lines, i)).count();
    let new_gaps = canonical
        .lines()
        .filter(|line| matches!(line.trim(), "rept 16" | "rept 32"))
        .count();
    if old.len() == new.len() && old_gaps == new_gaps {
        let mut out = String::new();
        let mut index = 0;
        for (line_index, line) in lines.iter().enumerate() {
            if let Some((prefix, values, suffix)) = row(line) {
                let count = values.split(',').count();
                if old[index..index + count] == new[index..index + count] {
                    out.push_str(line);
                } else {
                    out.push_str(prefix);
                    out.push(' ');
                    out.push_str(&names[index..index + count].join(", "));
                    out.push_str(suffix);
                }
                index += count;
            } else if (first..end).contains(&line_index) && gap(&lines, line_index) {
                let desired = if canonical.contains("rept 32\n") {
                    "32"
                } else {
                    "16"
                };
                let old_count = if line.contains("32") { "32" } else { "16" };
                out.push_str(&line.replacen(old_count, desired, 1));
            } else {
                out.push_str(line);
            }
        }
        return Ok(out.into_bytes());
    }
    // A resize changes banks and gaps. Rewrite only a simple table. Reject labels or macros
    // between rows if their purpose is unclear.
    let mut comments = Vec::new();
    let mut i = first;
    while i < end {
        let line = lines[i];
        if row(line).is_some() {
            if let Some((_, comment)) = line.split_once(';') {
                comments.push(format!(";{}", comment.trim_end_matches(['\r', '\n'])));
            }
            i += 1;
        } else if line.trim().is_empty() || line.trim_start().starts_with(';') {
            if !line.trim().is_empty() {
                comments.push(line.trim_end_matches(['\r', '\n']).into());
            }
            i += 1;
        } else if gap(&lines, i) {
            i += 3;
        } else {
            return Err(ProjectError::Format { path: path.into(), message: "cannot resize a palette table containing unrelated labels or macros; separate the table first".into() });
        }
    }
    let mut out = lines[..first].concat();
    for comment in comments {
        out.push_str(&comment);
        out.push_str(newline);
    }
    out.push_str(&canonical.replace('\n', newline));
    if !out.ends_with('\n') && end < lines.len() {
        out.push_str(newline);
    }
    out.push_str(&lines[end..].concat());
    Ok(out.into_bytes())
}

/// Verify a saved table with the same encoder that protects the rest of the file.
pub(crate) fn matches_save(path: &Path, original: &str, saved: &str) -> Result<bool, ProjectError> {
    // The table contains at most 256 palette names. Limit the line index for other text.
    if [original, saved]
        .into_iter()
        .any(|s| s.lines().take(65537).count() > 65536)
    {
        return Ok(false);
    }
    let names = codecs::parse_palette_map(saved).map_err(|e| ProjectError::codec(path, e))?;
    if names.is_empty() {
        return Ok(false);
    }
    let lines: Vec<_> = saved.lines().collect();
    let mut canonical = String::new();
    let mut gaps = 0;
    for (i, line) in lines.iter().enumerate() {
        if let Some((prefix, values, _)) = row(line) {
            let Some(bank) = prefix
                .trim()
                .strip_prefix("tilepal")
                .and_then(|s| s.trim().strip_suffix(','))
            else {
                return Ok(false);
            };
            let bank = bank.trim();
            if !matches!(bank, "0" | "1") {
                return Ok(false);
            }
            canonical.push_str(&format!("\ttilepal {bank}, {}\n", values.trim()));
        } else if gap(&lines, i) {
            gaps += 1;
            if gaps > 2 {
                return Ok(false);
            }
            canonical.push_str(&format!("\n{}\n\tdb $ff\nendr\n\n", line.trim()));
        }
    }
    if !saved.ends_with('\n') {
        canonical.pop();
    }
    Ok(encode(path, original, &canonical)? == saved.as_bytes())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recovery_checks_the_complete_table_and_bank_gaps() {
        let path = Path::new("town_palette_map.asm");
        let before = "Map:\r\n\ttilepal 0, RED ; keep\r\n\r\nrept 16\r\n\tdb $ff\r\nendr\r\n\r\n\ttilepal 1, WATER\r\nOther:\r\n";
        let canonical = "\ttilepal 0, GREEN\n\nrept 32\n\tdb $ff\nendr\n\n\ttilepal 1, WATER\n";
        for table in [
            canonical,
            "\ttilepal 0, GREEN, RED\n",
            "\ttilepal 0, RED, GRAY\n\nrept 16\n\tdb $ff\nendr\n\n\ttilepal 1, RED\n",
        ] {
            let after = String::from_utf8(encode(path, before, table).unwrap()).unwrap();
            assert!(matches_save(path, before, &after).unwrap(), "{after:?}");
        }
        for attempt in [
            before.replace("0, RED", "1, RED"),
            before.replace("keep", "lost"),
            before.replace("Other:", "\tendr\r\nOther:"),
            before.replace("Other:", "\trept 16\r\n\tdb $ff\r\n\tendr\r\nOther:"),
            before.replace("rept 16", "rept 42"),
        ] {
            assert!(
                !matches_save(path, before, &attempt).unwrap(),
                "{attempt:?}"
            );
        }
    }

    #[test]
    fn commas_inside_comments_do_not_create_palette_rows() {
        let original = "\ttilepal ; unused bank, RED\r\n\ttilepal 0, GRAY ; keep\r\n";
        let canonical = "\ttilepal 0, WATER\n";
        assert_eq!(
            encode(Path::new("palette_map.asm"), original, canonical).unwrap(),
            b"\ttilepal ; unused bank, RED\r\n\ttilepal 0, WATER ; keep\r\n"
        );
    }

    #[test]
    fn palette_row_indentation_matches_the_decoder() {
        let original = "\t\u{2003}tilepal 0, GRAY\n\ttilepal 0, RED\n";
        let canonical = "\ttilepal 0, WATER, GREEN\n";
        let saved = encode(Path::new("palette_map.asm"), original, canonical).unwrap();
        assert_eq!(
            saved,
            "\t\u{2003}tilepal 0, WATER\n\ttilepal 0, GREEN\n".as_bytes()
        );
    }
}
