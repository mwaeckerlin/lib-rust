use std::ops::Range;

use pulldown_cmark::{Event, HeadingLevel, Parser, Tag, TagEnd};

/// Returns the source byte range and plain text of the first level-one heading.
pub fn first_level_one_heading(markdown: &str) -> Option<(Range<usize>, String)> {
    let mut heading = None;
    let mut title = String::new();
    for (event, range) in Parser::new(markdown).into_offset_iter() {
        match event {
            Event::Start(Tag::Heading { level: HeadingLevel::H1, .. }) => heading = Some(range),
            Event::Text(text) | Event::Code(text) if heading.is_some() => title.push_str(&text),
            Event::SoftBreak | Event::HardBreak if heading.is_some() => title.push(' '),
            Event::End(TagEnd::Heading(HeadingLevel::H1)) => return heading.map(|range| (range, title.trim().to_owned())),
            _ => {}
        }
    }
    None
}

/// Escapes ASCII punctuation so plain text can be used as inline Markdown.
pub fn escape_inline(text: &str) -> String {
    let mut escaped = String::with_capacity(text.len());
    for character in text.chars() {
        if character.is_ascii_punctuation() {
            escaped.push('\\');
        }
        escaped.push(character);
    }
    escaped
}
