//! Recognise a deliberately small editable Markdown subset. The source, including
//! delimiters, always remains editable. Spans are in UTF-16 code units so Win32 can
//! apply typography without touching a character or mistaking an emoji for one unit.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Style {
    Heading,
    Marker,
    Strong,
    Emphasis,
    Code,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Span {
    pub start: i32,
    pub end: i32,
    pub style: Style,
}

// Do not let highlighting large notes or pathological delimiter sequences dominate
// a background autosave. Notes remain fully editable above these presentation limits.
const MAX_UNITS: usize = 512 * 1024;
const MAX_SPANS: usize = 8192;

pub fn spans(text: &str) -> Vec<Span> {
    let units: Vec<u16> = text.encode_utf16().take(MAX_UNITS + 1).collect();
    if units.len() > MAX_UNITS {
        return Vec::new();
    }
    let mut result = Vec::new();
    let mut offset = 0;
    let mut fenced = false;
    let mut search_budget = MAX_UNITS * 4;
    for line in units.split(|c| *c == 13 || *c == 10) {
        let next = offset + line.len();
        // RichEdit GT_DEFAULT uses one CR per paragraph; callers supply that raw
        // character stream, so the next line's first index is next + 1.
        let indent = line.iter().take_while(|c| **c == 32 || **c == 9).count();
        let rest = &line[indent..];
        let push = |spans: &mut Vec<Span>, start: usize, end: usize, style: Style| {
            if start < end && spans.len() < MAX_SPANS {
                spans.push(Span {
                    start: (offset + start) as i32,
                    end: (offset + end) as i32,
                    style,
                });
            }
        };
        if rest.starts_with(&[96, 96, 96]) || rest.starts_with(&[126, 126, 126]) {
            push(&mut result, indent, line.len(), Style::Code);
            fenced = !fenced;
        } else if fenced {
            push(&mut result, indent, line.len(), Style::Code);
        } else {
            let hashes = rest.iter().take_while(|c| **c == 35).count();
            if (1..=6).contains(&hashes) && rest.get(hashes) == Some(&32) {
                push(&mut result, indent, line.len(), Style::Heading);
            } else {
                let digits = rest.iter().take_while(|c| (48..=57).contains(*c)).count();
                let marker =
                    if rest.len() >= 2 && matches!(rest[0], 42 | 43 | 45 | 62) && rest[1] == 32 {
                        1
                    } else if digits > 0
                        && rest.get(digits) == Some(&46)
                        && rest.get(digits + 1) == Some(&32)
                    {
                        digits + 1
                    } else {
                        0
                    };
                push(&mut result, indent, indent + marker, Style::Marker);
                // The markers themselves are retained. A code span has priority;
                // escaped delimiters and unmatched punctuation remain unstyled.
                let mut i = indent + marker;
                while i < line.len() && result.len() < MAX_SPANS {
                    if line[i] == 92 {
                        i = (i + 2).min(line.len());
                        continue;
                    }
                    let (mark, n, style) = match line[i] {
                        96 => (96, 1, Style::Code),
                        m @ (42 | 95) => {
                            let count = if line.get(i + 1) == Some(&m) { 2 } else { 1 };
                            // Avoid highlighting underscores inside file names.
                            if m == 95 && i > 0 && ascii_word(line[i - 1]) {
                                i += count;
                                continue;
                            }
                            (
                                m,
                                count,
                                if count == 2 {
                                    Style::Strong
                                } else {
                                    Style::Emphasis
                                },
                            )
                        }
                        _ => {
                            i += 1;
                            continue;
                        }
                    };
                    let start = i + n;
                    if start >= line.len() || (style != Style::Code && line[start] == 32) {
                        i = start;
                        continue;
                    }
                    let mut end = start;
                    while end < line.len() {
                        if search_budget == 0 {
                            return result;
                        }
                        search_budget -= 1;
                        if line[end] == 92 && style != Style::Code {
                            end = (end + 2).min(line.len());
                            continue;
                        }
                        if end > start
                            && line
                                .get(end..end + n)
                                .is_some_and(|values| values.iter().all(|v| *v == mark))
                            && (style == Style::Code
                                || (line[end - 1] != 32
                                    && (mark != 95
                                        || line.get(end + n).is_none_or(|c| !ascii_word(*c)))))
                        {
                            break;
                        }
                        end += 1;
                    }
                    if end < line.len() && end + n <= line.len() {
                        push(&mut result, i, end + n, style);
                        i = end + n;
                    } else {
                        // The failed search saw the entire suffix without a close.
                        // Skip this delimiter family for this line, keeping work bounded.
                        i = start;
                        // Bound total scanning even for long sequences of different punctuation.
                        if end.saturating_sub(start) > 2048 {
                            break;
                        }
                    }
                }
            }
        }
        offset = next + 1;
        if result.len() >= MAX_SPANS {
            break;
        }
    }
    result
}

fn ascii_word(value: u16) -> bool {
    value <= 127 && (value as u8).is_ascii_alphanumeric()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn actual_source_offsets_include_utf16_and_paragraphs() {
        let result = spans("# Heading\r- item **bold**\r😀 *italic* and `code`");
        assert!(result.contains(&Span {
            start: 0,
            end: 9,
            style: Style::Heading
        }));
        assert!(result.contains(&Span {
            start: 10,
            end: 11,
            style: Style::Marker
        }));
        assert!(result.iter().any(|s| s.style == Style::Strong));
        let italic = result.iter().find(|s| s.style == Style::Emphasis).unwrap();
        let units: Vec<_> = "# Heading\r- item **bold**\r😀 *italic* and `code`"
            .encode_utf16()
            .collect();
        assert_eq!(
            String::from_utf16(&units[italic.start as usize..italic.end as usize]).unwrap(),
            "*italic*"
        );
    }
    #[test]
    fn leaves_unmatched_and_escaped_markers_as_text() {
        assert!(spans("plain path_name.md \\*escaped and **unfinished").is_empty());
        let result = spans("```rust\r**not bold**\r```");
        assert_eq!(result.len(), 3);
        assert!(result.iter().all(|s| s.style == Style::Code));
        assert!(spans(&"x".repeat(MAX_UNITS + 1)).is_empty());
    }
}
