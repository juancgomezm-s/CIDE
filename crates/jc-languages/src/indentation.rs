//! Leading whitespace only. Strings, heredocs and significant indentation are
//! protected; this is deliberately not a whitespace-rewriting pretty printer.
use crate::{syntax, LanguageProfile};
use std::ops::Range;

pub const MAX_SOURCE: usize = 8 * 1024 * 1024;
const MAX_LINES: usize = 100_000;
const MAX_DEPTH: usize = 128;

#[derive(Debug, PartialEq, Eq)]
pub struct IndentEdit {
    pub range: Range<usize>,
    pub spaces: usize,
}
struct Line {
    start: usize,
    end: usize,
    body: usize,
}
fn columns(bytes: &[u8], tab: usize) -> usize {
    bytes.iter().fold(0, |n, b| {
        if *b == b'\t' {
            n + tab - n % tab
        } else {
            n + 1
        }
    })
}
fn lines(bytes: &[u8]) -> Result<Vec<Line>, &'static str> {
    let mut result = Vec::new();
    let mut start = usize::from(bytes.starts_with(&[0xef, 0xbb, 0xbf])) * 3;
    while start < bytes.len() {
        if result.len() == MAX_LINES {
            return Err("Autoindentar admite hasta 100 000 líneas por documento");
        }
        let mut end = start;
        while end < bytes.len() && !matches!(bytes[end], b'\r' | b'\n') {
            end += 1;
        }
        let body = start
            + bytes[start..end]
                .iter()
                .take_while(|b| matches!(b, b' ' | b'\t'))
                .count();
        result.push(Line { start, end, body });
        start = end + usize::from(end < bytes.len());
        if bytes.get(end..end + 2) == Some(b"\r\n") {
            start += 1;
        }
    }
    Ok(result)
}
fn blank(mask: &mut [u8], range: Range<usize>) {
    for b in &mut mask[range] {
        if !matches!(*b, b'\r' | b'\n') {
            *b = b' ';
        }
    }
}
fn protect(lines: &[Line], flags: &mut [bool], range: &Range<usize>) {
    let first = lines.partition_point(|line| line.start <= range.start);
    for (line, flag) in lines[first..].iter().zip(&mut flags[first..]) {
        if line.start >= range.end {
            break;
        }
        *flag = true;
    }
}
fn is_word(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b >= 0x80 || matches!(b, b'_' | b'-' | b'&')
}
fn flush_literal(
    pending: &mut Option<(syntax::SyntaxKind, Range<usize>)>,
    lines: &[Line],
    flags: &mut [bool],
    mask: &mut [u8],
) {
    if let Some((_, range)) = pending.take() {
        protect(lines, flags, &range);
        blank(mask, range);
    }
}
fn words(bytes: &[u8]) -> Vec<String> {
    bytes
        .split(|b| !is_word(*b))
        .filter(|w| !w.is_empty())
        .map(|w| String::from_utf8_lossy(w).to_ascii_uppercase())
        .collect()
}

/// Source ranges refer to the original bytes, including its BOM and exact EOLs.
/// Planning is atomic: an exhausted lexical/depth/source budget returns no edits.
pub fn plan(
    profile: &LanguageProfile,
    bytes: &[u8],
    selection: Option<Range<usize>>,
) -> Result<Vec<IndentEdit>, &'static str> {
    if bytes.len() > MAX_SOURCE {
        return Err("Autoindentar admite hasta 8 MiB por documento; no se modificó el archivo");
    }
    let lines = lines(bytes)?;
    let mut mask = bytes.to_vec();
    let mut protected = vec![false; lines.len()];
    if profile.syntax_profile() != syntax::SyntaxProfile::Plain && profile.id != "markdown" {
        let mut state = syntax::LexerState::default();
        let mut pending: Option<(syntax::SyntaxKind, Range<usize>)> = None;
        syntax::scan(
            profile.syntax_profile(),
            &mut state,
            bytes,
            0,
            true,
            |span| {
                if matches!(
                    span.kind,
                    syntax::SyntaxKind::String
                        | syntax::SyntaxKind::Comment
                        | syntax::SyntaxKind::Preprocessor
                ) {
                    if let Some((_, range)) = pending.as_mut().filter(|(kind, range)| {
                        *kind == span.kind && range.end == span.source.start
                    }) {
                        range.end = span.source.end;
                    } else {
                        flush_literal(&mut pending, &lines, &mut protected, &mut mask);
                        pending = Some((span.kind, span.source));
                    }
                } else {
                    flush_literal(&mut pending, &lines, &mut protected, &mut mask);
                }
            },
        );
        flush_literal(&mut pending, &lines, &mut protected, &mut mask);
        if state.limited() {
            return Err("No se pudo analizar todo el archivo para autoindentar con seguridad");
        }
    } else if !matches!(profile.id, "html" | "xml" | "markdown" | "text") {
        mask_other(profile.id, bytes, &lines, &mut mask, &mut protected);
    }
    if profile.id == "markdown" {
        let mut fence: Option<(u8, usize)> = None;
        for (line, flag) in lines.iter().zip(&mut protected) {
            let body = &bytes[line.body..line.end];
            let marker = body
                .first()
                .copied()
                .filter(|b| matches!(b, b'\x60' | b'~'));
            let count = marker.map_or(0, |b| body.iter().take_while(|c| **c == b).count());
            *flag = fence.is_some() || columns(&bytes[line.start..line.body], 4) >= 4;
            if count >= 3 {
                *flag = true;
                if fence.is_some_and(|(b, n)| marker == Some(b) && count >= n) {
                    fence = None;
                } else if fence.is_none() {
                    fence = Some((marker.unwrap(), count));
                }
            }
        }
    }
    let desired = match profile.id {
        "html" | "xml" => markup(bytes, &lines, &mut protected, profile.id == "html")?,
        "python" | "yaml" => semantic_levels(bytes, &lines, &mut protected, profile.id)?,
        "markdown" | "text" => lines
            .iter()
            .map(|l| columns(&bytes[l.start..l.body], 4))
            .collect(),
        _ => structured(profile.id, &mask, &lines)?,
    };
    let mut result = Vec::new();
    for (index, line) in lines.iter().enumerate() {
        if protected[index] || line.body == line.end {
            continue;
        }
        if selection
            .as_ref()
            .is_some_and(|range| line.end < range.start || line.start >= range.end)
        {
            continue;
        }
        let spaces = desired[index];
        if spaces > MAX_DEPTH * 4 {
            return Err("Autoindentar supera la profundidad segura de 128 niveles");
        }
        let prefix = &bytes[line.start..line.body];
        if prefix.len() != spaces || prefix.iter().any(|b| *b != b' ') {
            result.push(IndentEdit {
                range: line.start..line.body,
                spaces,
            });
        }
    }
    Ok(result)
}

fn semantic_levels(
    bytes: &[u8],
    lines: &[Line],
    protected: &mut [bool],
    id: &str,
) -> Result<Vec<usize>, &'static str> {
    let mut stack = vec![0];
    let unit = if id == "yaml" { 2 } else { 4 };
    let mut result = Vec::with_capacity(lines.len());
    let mut scalar: Option<usize> = None;
    for (line, protected) in lines.iter().zip(protected) {
        let width = columns(
            &bytes[line.start..line.body],
            if id == "python" { 8 } else { 4 },
        );
        if *protected || line.body == line.end {
            result.push(width);
            continue;
        }
        let body = &bytes[line.body..line.end];
        // YAML block scalar contents are data, including their indentation.
        if scalar.is_some_and(|base| width > base) {
            *protected = true;
            result.push(width);
            continue;
        }
        scalar = None;
        if !body.starts_with(b"#") {
            while stack.last().is_some_and(|last| width < *last) {
                stack.pop();
            }
            if stack.last().copied() != Some(width) {
                stack.push(width);
            }
        }
        if stack.len() > MAX_DEPTH {
            return Err("Autoindentar supera 128 niveles");
        }
        // Keep YAML levels at their original columns: moving the scalar header
        // without moving its literal body would silently change its value.
        result.push(if id == "yaml" {
            width
        } else {
            stack.len().saturating_sub(1) * unit
        });
        if id == "yaml" && body.iter().any(|b| matches!(b, b'|' | b'>')) {
            scalar = Some(width);
        }
    }
    Ok(result)
}

fn mask_other(id: &str, bytes: &[u8], lines: &[Line], mask: &mut [u8], protected: &mut [bool]) {
    let mut i = 0;
    let mut heredoc: Option<Vec<u8>> = None;
    while i < bytes.len() {
        if let Some(end) = &heredoc {
            let start = i;
            let finish = bytes[i..]
                .iter()
                .position(|b| *b == b'\n')
                .map_or(bytes.len(), |n| i + n + 1);
            let body = &bytes[start..finish];
            let value = body.strip_suffix(b"\n").unwrap_or(body);
            let value = value.strip_suffix(b"\r").unwrap_or(value);
            let value = value.strip_prefix(b"\t").unwrap_or(value);
            if value == end {
                heredoc = None;
            }
            let line = lines.partition_point(|line| line.start < start);
            if let Some(flag) = protected.get_mut(line) {
                *flag = true;
            }
            blank(mask, start..finish);
            i = finish;
            continue;
        }
        let start = i;
        let rest = &bytes[i..];
        let block = if rest.starts_with(b"/*") {
            Some((b"*/".as_slice(), 2))
        } else if id == "powershell" && rest.starts_with(b"<#") {
            Some((b"#>".as_slice(), 2))
        } else {
            None
        };
        if let Some((end, skip)) = block {
            i += skip;
            while i < bytes.len() && !bytes[i..].starts_with(end) {
                i += 1;
            }
            i = (i + end.len()).min(bytes.len());
        } else if (matches!(id, "python" | "yaml" | "toml" | "shell" | "powershell")
            && bytes[i] == b'#')
            || (id == "sql" && rest.starts_with(b"--"))
        {
            while i < bytes.len() && !matches!(bytes[i], b'\r' | b'\n') {
                i += 1;
            }
        } else if id == "shell" && rest.starts_with(b"<<") && !rest.starts_with(b"<<<") {
            i += 2;
            if bytes.get(i) == Some(&b'-') {
                i += 1;
            }
            while bytes.get(i).is_some_and(u8::is_ascii_whitespace)
                && !matches!(bytes[i], b'\r' | b'\n')
            {
                i += 1;
            }
            let quote = bytes.get(i).copied().filter(|b| matches!(b, b'\'' | b'"'));
            i += usize::from(quote.is_some());
            let begin = i;
            while bytes.get(i).is_some_and(|b| is_word(*b)) {
                i += 1;
            }
            if i > begin {
                heredoc = Some(bytes[begin..i].to_vec());
            }
            i += usize::from(quote.is_some() && bytes.get(i) == quote.as_ref());
            while i < bytes.len() && bytes[i] != b'\n' {
                i += 1;
            }
            i += usize::from(i < bytes.len());
        } else if id == "sql" && bytes[i] == b'$' {
            let mut end = i + 1;
            while bytes
                .get(end)
                .is_some_and(|b| b.is_ascii_alphanumeric() || *b == b'_')
            {
                end += 1;
            }
            if bytes.get(end) != Some(&b'$') {
                i += 1;
                continue;
            }
            let delimiter = &bytes[i..=end];
            i = end + 1;
            while i < bytes.len() && !bytes[i..].starts_with(delimiter) {
                i += 1;
            }
            i = (i + delimiter.len()).min(bytes.len());
        } else if matches!(bytes[i], b'\'' | b'"' | b'\x60') {
            let quote = bytes[i];
            let triple = matches!(id, "python" | "toml") && rest.starts_with(&[quote; 3]);
            let count = if triple { 3 } else { 1 };
            i += count;
            while i < bytes.len() {
                if bytes[i] == b'\\' {
                    i = (i + 2).min(bytes.len());
                    continue;
                }
                if bytes[i..].starts_with(&[quote; 3][..count]) {
                    i += count;
                    if !triple && bytes.get(i) == Some(&quote) {
                        i += 1;
                        continue;
                    }
                    break;
                }
                i += 1;
            }
        } else {
            i += 1;
            continue;
        }
        protect(lines, protected, &(start..i));
        blank(mask, start..i);
    }
}

fn structured(id: &str, mask: &[u8], lines: &[Line]) -> Result<Vec<usize>, &'static str> {
    let mut stack = Vec::new();
    let mut blocks: usize = 0;
    let mut clause = false;
    let mut single = false;
    let mut abl_header = false;
    let mut abl_continuation = false;
    let mut result = Vec::with_capacity(lines.len());
    for line in lines {
        let code = &mask[line.body..line.end];
        let w = words(code);
        let first = w.first().map(String::as_str).unwrap_or("");
        let leading = code
            .iter()
            .take_while(|b| matches!(b, b'}' | b']' | b')' | b' ' | b'\t'))
            .filter(|b| matches!(b, b'}' | b']' | b')'))
            .count();
        let closes_block = match id {
            "abl" | "sql" => first == "END",
            "shell" => matches!(first, "FI" | "DONE" | "ESAC" | "ELSE" | "ELIF"),
            _ => false,
        };
        let branch = id == "abl" && first == "ELSE";
        let sql_clause = id == "sql"
            && matches!(
                first,
                "SELECT"
                    | "FROM"
                    | "WHERE"
                    | "GROUP"
                    | "ORDER"
                    | "HAVING"
                    | "JOIN"
                    | "LEFT"
                    | "RIGHT"
                    | "UNION"
                    | "LIMIT"
                    | "SET"
                    | "VALUES"
            );
        let level =
            stack.len().saturating_sub(leading) + blocks.saturating_sub(usize::from(closes_block));
        result.push(
            (level
                + usize::from(single && !branch && !code.starts_with(b"{"))
                + usize::from(id == "abl" && abl_continuation && !closes_block && !branch)
                + usize::from(id == "sql" && clause && !sql_clause && !closes_block))
                * 4,
        );
        if w.is_empty() && code.iter().all(u8::is_ascii_whitespace) {
            continue;
        }
        single = false;
        if closes_block {
            blocks = blocks.saturating_sub(1);
        }
        match id {
            "abl" => {
                // A colon opens a block only after a structural keyword, never
                // after an object member, include parameter or statement label.
                let mut opened = false;
                for part in code
                    .split(|b| *b == b':')
                    .take(code.iter().filter(|b| **b == b':').count())
                {
                    let p = words(part);
                    let head = p.first().map(String::as_str).unwrap_or("");
                    if matches!(
                        head,
                        "PROCEDURE"
                            | "FUNCTION"
                            | "METHOD"
                            | "CLASS"
                            | "INTERFACE"
                            | "CONSTRUCTOR"
                            | "DESTRUCTOR"
                            | "DO"
                            | "REPEAT"
                            | "FOR"
                            | "CASE"
                            | "CATCH"
                            | "FINALLY"
                    ) || p.last().is_some_and(|word| word == "DO")
                    {
                        blocks += 1;
                        opened = true;
                    }
                }
                if !opened && abl_header && code.contains(&b':') {
                    blocks += 1;
                    opened = true;
                }
                abl_header = !opened
                    && !code.contains(&b'.')
                    && matches!(first, "FOR" | "PROCEDURE" | "FUNCTION" | "METHOD" | "CLASS");
                abl_continuation = !opened
                    && !closes_block
                    && !code.contains(&b'.')
                    && !code.contains(&b':')
                    && (abl_continuation
                        || matches!(
                            first,
                            "DEFINE" | "DEF" | "ASSIGN" | "FOR" | "FIND" | "CREATE"
                        ));
                single = w
                    .last()
                    .is_some_and(|word| word == "THEN" || word == "ELSE");
            }
            "sql" => {
                let cases = w.iter().filter(|word| word.as_str() == "CASE").count();
                let ends = w
                    .iter()
                    .filter(|word| word.as_str() == "END")
                    .count()
                    .saturating_sub(usize::from(closes_block));
                blocks = blocks.saturating_sub(ends) + cases;
                if first == "BEGIN"
                    && !w
                        .iter()
                        .any(|word| matches!(word.as_str(), "TRANSACTION" | "WORK"))
                {
                    blocks += 1;
                }
                if sql_clause {
                    clause = true;
                }
                if code.contains(&b';') || closes_block {
                    clause = false;
                }
            }
            "shell" => {
                if matches!(first, "ELSE" | "ELIF")
                    || matches!(first, "THEN" | "DO")
                    || (matches!(first, "IF" | "FOR" | "WHILE" | "UNTIL" | "SELECT")
                        && w.iter().any(|word| matches!(word.as_str(), "THEN" | "DO")))
                    || first == "CASE"
                {
                    blocks += 1;
                }
            }
            _ => {
                single = !code.contains(&b'{')
                    && (matches!(first, "IF" | "FOR" | "WHILE" | "FOREACH" | "ELSE")
                        && !code.contains(&b';'));
            }
        }
        for byte in code {
            match byte {
                b'{' | b'[' | b'(' => stack.push(*byte),
                b'}' | b']' | b')' => {
                    let open = match byte {
                        b'}' => b'{',
                        b']' => b'[',
                        _ => b'(',
                    };
                    if stack.last() == Some(&open) {
                        stack.pop();
                    }
                }
                _ => {}
            }
            if stack.len() + blocks > MAX_DEPTH {
                return Err("Autoindentar supera 128 niveles");
            }
        }
    }
    Ok(result)
}

fn markup(
    bytes: &[u8],
    lines: &[Line],
    protected: &mut [bool],
    html: bool,
) -> Result<Vec<usize>, &'static str> {
    let mut events: Vec<(usize, bool)> = Vec::new();
    let mut i = 0;
    let mut raw: Option<Vec<u8>> = None;
    while i < bytes.len() {
        if let Some(tag) = &raw {
            if bytes[i..]
                .get(..tag.len())
                .is_some_and(|part| part.eq_ignore_ascii_case(tag))
            {
                let line = lines
                    .partition_point(|line| line.start <= i)
                    .saturating_sub(1);
                if let Some(flag) = protected.get_mut(line) {
                    *flag = true;
                }
                raw = None;
            } else {
                let line = lines.partition_point(|line| line.start < i);
                if lines.get(line).is_some_and(|line| line.start == i) {
                    protected[line] = true;
                }
                i += 1;
                continue;
            }
        }
        if bytes[i] != b'<' {
            i += 1;
            continue;
        }
        let start = i;
        let marker = if bytes[i..].starts_with(b"<!--") {
            Some((4, b"-->".as_slice()))
        } else if bytes[i..].starts_with(b"<![CDATA[") {
            Some((9, b"]]>".as_slice()))
        } else {
            None
        };
        if let Some((skip, end)) = marker {
            i += skip;
            while i < bytes.len() && !bytes[i..].starts_with(end) {
                i += 1;
            }
            i = (i + end.len()).min(bytes.len());
            protect(lines, protected, &(start..i));
            continue;
        }
        let close = bytes.get(i + 1) == Some(&b'/');
        let begin = i + 1 + usize::from(close);
        let mut end = begin;
        while bytes
            .get(end)
            .is_some_and(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b':' | b'_'))
        {
            end += 1;
        }
        if end == begin {
            i += 1;
            continue;
        }
        let tag = String::from_utf8_lossy(&bytes[begin..end]).to_ascii_lowercase();
        i = end;
        let mut quote = None;
        while i < bytes.len() {
            if let Some(q) = quote {
                if bytes[i] == q {
                    quote = None;
                }
            } else if matches!(bytes[i], b'\'' | b'"') {
                quote = Some(bytes[i]);
            } else if bytes[i] == b'>' {
                break;
            }
            i += 1;
        }
        if i == bytes.len() {
            break;
        }
        let self_close = bytes.get(i.wrapping_sub(1)) == Some(&b'/')
            || (html
                && matches!(
                    tag.as_str(),
                    "area"
                        | "base"
                        | "br"
                        | "col"
                        | "embed"
                        | "hr"
                        | "img"
                        | "input"
                        | "link"
                        | "meta"
                        | "param"
                        | "source"
                        | "track"
                        | "wbr"
                ));
        protect(lines, protected, &(start..i));
        if !self_close {
            events.push((start, close));
        }
        if !close
            && !self_close
            && html
            && matches!(tag.as_str(), "pre" | "textarea" | "script" | "style")
        {
            raw = Some(format!("</{tag}").into_bytes());
        }
        i += 1;
    }
    let mut depth: usize = 0;
    let mut cursor = 0;
    let mut result = Vec::with_capacity(lines.len());
    for line in lines {
        let close = events
            .get(cursor)
            .is_some_and(|(offset, close)| *offset == line.body && *close);
        result.push(depth.saturating_sub(usize::from(close)) * 4);
        while let Some(&(offset, close)) = events.get(cursor) {
            if offset >= line.end {
                break;
            }
            depth = if close {
                depth.saturating_sub(1)
            } else {
                depth + 1
            };
            if depth > MAX_DEPTH {
                return Err("Autoindentar supera 128 niveles");
            }
            cursor += 1;
        }
    }
    Ok(result)
}

#[cfg(test)]
mod tests;
