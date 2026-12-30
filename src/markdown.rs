//! Standalone Fermata fences and reader-facing Markdown escaping.

use anyhow::{Context, Result, ensure};
use pulldown_cmark::{CodeBlockKind, Event, Parser, Tag, TagEnd};
use std::path::Path;

fn closed_fence(source: &str) -> bool {
    let mut lines = source.lines();
    let Some(open) = lines.next() else {
        return false;
    };
    let Some(delimiter) = open.chars().next() else {
        return false;
    };
    if !matches!(delimiter, '`' | '~') {
        return false;
    }
    let length = open.chars().take_while(|&c| c == delimiter).count();
    let Some(close) = lines.last() else {
        return false;
    };
    let close = close.trim_start_matches(' ');
    let count = close.chars().take_while(|&c| c == delimiter).count();
    count >= length && close[count..].trim().is_empty()
}

// Preserve everything outside requested fences byte for byte.
pub(crate) fn replace(
    markdown: &str,
    path: &Path,
    mut render: impl FnMut(&str, &str) -> Result<String>,
) -> Result<String> {
    let mut events = Parser::new(markdown).into_offset_iter();
    let mut out = String::new();
    let mut cursor = 0;
    let mut containers = 0usize;
    while let Some((event, span)) = events.next() {
        match &event {
            Event::Start(Tag::List(_) | Tag::BlockQuote(_)) => containers += 1,
            Event::End(TagEnd::List(_) | TagEnd::BlockQuote(_)) => containers -= 1,
            _ => {}
        }
        let Event::Start(Tag::CodeBlock(CodeBlockKind::Fenced(info))) = event else {
            continue;
        };
        let mut words = info.split_whitespace();
        if words.next() != Some("fermata") {
            continue;
        }
        let alt = words.collect::<Vec<_>>().join(" ");
        let line = markdown[..span.start]
            .bytes()
            .filter(|b| *b == b'\n')
            .count()
            + 1;
        let location = || format!("{}:{line} (fermata)", path.display());
        ensure!(
            containers == 0,
            "{}: use a standalone fence outside lists and quotes",
            location()
        );
        let mut code = String::new();
        let mut end = span.end;
        for (event, pos) in events.by_ref() {
            match event {
                Event::Text(text) => code.push_str(&text),
                Event::End(TagEnd::CodeBlock) => {
                    end = pos.end;
                    break;
                }
                _ => {}
            }
        }
        ensure!(
            closed_fence(&markdown[span.start..end]),
            "{}: unclosed fence",
            location()
        );
        out.push_str(&markdown[cursor..span.start]);
        out.push_str(&render(&code, &alt).with_context(location)?);
        cursor = end;
    }
    out.push_str(&markdown[cursor..]);
    Ok(out)
}

pub(crate) fn markdown_text(text: &str) -> String {
    text.chars()
        .flat_map(|c| {
            c.is_ascii_punctuation()
                .then_some('\\')
                .into_iter()
                .chain([c])
        })
        .collect()
}

pub(crate) fn html_attribute(text: &str) -> String {
    text.chars()
        .map(|c| match c {
            '&' => "&amp;".to_string(),
            '<' => "&lt;".to_string(),
            '>' => "&gt;".to_string(),
            '"' => "&quot;".to_string(),
            '\'' => "&#39;".to_string(),
            _ => c.to_string(),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_closed_fence_requires_matching_complete_delimiter() {
        for input in [
            "",
            "`",
            "~~~",
            "~~~text\nbody",
            "~~~text\n```",
            "~~~text\n~~",
            "~~~text\n~~~ extra",
        ] {
            assert!(!closed_fence(input), "{input:?}");
        }
        assert!(closed_fence("~~~text\nbody\n~~~~\n"));
        assert!(closed_fence("```text\nbody\n  ```\r\n"));
    }
}
