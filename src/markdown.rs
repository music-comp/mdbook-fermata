//! Standalone Fermata fences and reader-facing Markdown escaping.

use anyhow::{Context, Result, ensure};
use pulldown_cmark::{CodeBlockKind, Event, Parser, Tag, TagEnd};
use std::path::Path;

/// Reader-facing text belongs to each fence, even when scores share media.
#[derive(Default)]
pub(crate) struct FenceOptions {
    pub(crate) caption: Option<String>,
    pub(crate) alt_text: Option<String>,
}

fn parse_options(mut rest: &str) -> Result<FenceOptions> {
    let mut options = FenceOptions::default();
    while !rest.is_empty() {
        let option = rest.strip_prefix(',').context(
            r#"expected a comma before each option. Replace positional descriptions with fermata,alt-text:"...""#,
        )?;
        let (name, value) = option
            .split_once(':')
            .context(r#"expected caption:"..." or alt-text:"...""#)?;
        let name = name.trim();
        let slot = match name {
            "caption" => &mut options.caption,
            "alt-text" => &mut options.alt_text,
            _ => anyhow::bail!("unknown fence option {name:?}"),
        };
        ensure!(slot.is_none(), "duplicate {name} option");

        // Decode one quoted string. Commas inside the value are ordinary text.
        let value = value.trim_start();
        let mut strings = serde_json::Deserializer::from_str(value).into_iter::<String>();
        let text = strings
            .next()
            .context("expected a quoted string")?
            .with_context(|| format!("expected a double-quoted string for {name}"))?;
        ensure!(!text.trim().is_empty(), "{name} cannot be empty");
        ensure!(
            !text.contains(char::is_control),
            "{name} cannot contain control characters"
        );
        *slot = Some(text);
        rest = value[strings.byte_offset()..].trim_start();
    }
    Ok(options)
}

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
    mut render: impl FnMut(&str, &FenceOptions) -> Result<String>,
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
        if info.split(|c: char| c == ',' || c.is_whitespace()).next() != Some("fermata") {
            continue;
        }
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
        // pulldown-cmark unescapes the info string, including escaped quotes.
        // Read the original opener so the string decoder sees those escapes.
        let opener = markdown[span.clone()].lines().next().unwrap_or_default();
        let suffix = opener
            .trim_start_matches(['~', '`'])
            .trim()
            .strip_prefix("fermata")
            .context("invalid fence name")
            .with_context(location)?;
        let options = parse_options(suffix.trim_start()).with_context(location)?;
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
        out.push_str(&render(&code, &options).with_context(location)?);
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
    fn test_replace_quoted_options_preserve_literal_punctuation() -> Result<()> {
        let input = r#"  ~~~fermata, caption: "Listen, then \"play\": D\\G", alt-text: "D & G ♫"
  music
  ~~~

~~~fermata-extra,caption:"Unrelated"
leave alone
~~~
"#;
        let output = replace(input, Path::new("chapter.md"), |_, options| {
            assert_eq!(
                options.caption.as_deref(),
                Some(r#"Listen, then "play": D\G"#)
            );
            assert_eq!(options.alt_text.as_deref(), Some("D & G ♫"));
            Ok("score".into())
        })?;
        assert_eq!(
            output,
            "  score\n\n~~~fermata-extra,caption:\"Unrelated\"\nleave alone\n~~~\n"
        );
        Ok(())
    }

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
