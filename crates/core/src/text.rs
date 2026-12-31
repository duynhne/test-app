use crate::Error;
fn is_word(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}
// Match the original string once. A replacement cannot trigger another rule.
pub fn clean(input: &str, dict: &[(&str, &str)]) -> String {
    let input = input.split_whitespace().collect::<Vec<_>>().join(" ");
    replace_phrases(&input, dict)
}

pub fn replace_phrases(input: &str, dict: &[(&str, &str)]) -> String {
    let mut out = String::new();
    let mut pos = 0;
    while pos < input.len() {
        let rest = &input[pos..];
        let left = input[..pos].chars().next_back().is_none_or(|c| !is_word(c));
        let found = dict
            .iter()
            .filter(|(src, _)| {
                left && !src.is_empty()
                    && rest.starts_with(src)
                    && rest[src.len()..].chars().next().is_none_or(|c| !is_word(c))
            })
            .max_by_key(|(src, _)| src.len());
        if let Some((src, dst)) = found {
            out.push_str(dst);
            pos += src.len();
        } else if let Some(c) = rest.chars().next() {
            out.push(c);
            pos += c.len_utf8();
        }
    }
    out
}

macro_rules! templates {
 ($($key:literal),*)=>{pub const TEMPLATES:&[(&str,&str)]=&[$(($key,include_str!(concat!("../../../resources/templates/",$key,".md")))),*];}
}
templates!(
    "general",
    "review",
    "debug",
    "architecture",
    "refactor",
    "research",
    "docs",
    "incident"
);
pub fn prompt(name: &str, task: &str, constraints: &str) -> Result<String, Error> {
    let task = task.trim();
    let constraints = constraints.trim();
    if task.is_empty() {
        return Err(Error::Invalid);
    }
    let template = TEMPLATES
        .iter()
        .find(|(n, _)| *n == name)
        .ok_or(Error::Missing)?
        .1;
    let extra = if constraints.is_empty() {
        String::new()
    } else {
        format!("\n\n## Constraints\n{constraints}")
    };
    Ok(format!(
        "## Task\n{task}{extra}\n\n## Expected output\n{}",
        template.trim()
    ))
}
