#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Block {
    Paragraph(String),
    List(Vec<String>),
}

/// Empty lines separate blocks and lines starting with a dash and space become list items.
pub fn blocks(text: &str) -> Vec<Block> {
    let mut out = Vec::new();
    let mut paragraph: Vec<&str> = Vec::new();
    let mut items = Vec::new();
    let flush_paragraph = |paragraph: &mut Vec<&str>, out: &mut Vec<Block>| {
        if !paragraph.is_empty() {
            out.push(Block::Paragraph(paragraph.join(" ")));
            paragraph.clear();
        }
    };
    let flush_items = |items: &mut Vec<String>, out: &mut Vec<Block>| {
        if !items.is_empty() {
            out.push(Block::List(std::mem::take(items)));
        }
    };
    for line in text.lines().map(str::trim) {
        if let Some(item) = line.strip_prefix('-').filter(|rest| rest.is_empty() || rest.starts_with(' ')) {
            flush_paragraph(&mut paragraph, &mut out);
            let item = item.trim();
            if !item.is_empty() {
                items.push(item.to_owned());
            }
        } else if line.is_empty() {
            flush_paragraph(&mut paragraph, &mut out);
            flush_items(&mut items, &mut out);
        } else {
            flush_items(&mut items, &mut out);
            paragraph.push(line);
        }
    }
    flush_paragraph(&mut paragraph, &mut out);
    flush_items(&mut items, &mut out);
    out
}
