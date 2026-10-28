use std::fs;
use std::io;
use std::path::Path;

// Core currently exposes bounded file access but no directory iterator. Keep only
// discovery at this native boundary; Terrane validates and opens every source
// through no-follow, directory-anchored file handles before parsing it.
fn discover(root: &Path) -> io::Result<Vec<String>> {
    let records = root.join("records");
    match fs::symlink_metadata(&records) {
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => return Err(error),
        Ok(metadata) if !metadata.is_dir() || metadata.is_symlink() => {
            return Err(io::Error::other("records must be a real directory"));
        }
        Ok(_) => {}
    }
    let mut pending = vec![records];
    let mut sources = Vec::new();
    while let Some(directory) = pending.pop() {
        for entry in fs::read_dir(directory)? {
            let entry = entry?;
            let kind = entry.file_type()?;
            let path = entry.path();
            if kind.is_symlink() {
                return Err(io::Error::other(format!(
                    "symbolic links are not allowed in authored records: {}",
                    path.display()
                )));
            }
            if kind.is_dir() {
                pending.push(path);
            } else if kind.is_file()
                && matches!(
                    path.extension().and_then(|part| part.to_str()),
                    Some("yaml" | "yml")
                )
            {
                let relative = path.strip_prefix(root).map_err(io::Error::other)?;
                let text = relative.to_str().ok_or_else(|| {
                    io::Error::other("authored record paths must be Unicode text")
                })?;
                sources.push(text.replace(std::path::MAIN_SEPARATOR, "/"));
            }
        }
    }
    sources.sort_unstable();
    Ok(sources)
}

pub(crate) fn quoted(output: &mut String, text: &str) {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    output.push('"');
    for character in text.chars() {
        match character {
            '"' => output.push_str("\\\""),
            '\\' => output.push_str("\\\\"),
            '\n' => output.push_str("\\n"),
            '\r' => output.push_str("\\r"),
            '\t' => output.push_str("\\t"),
            value if value < '\u{20}' => {
                let byte = value as u8;
                output.push_str("\\u00");
                output.push(HEX[(byte >> 4) as usize] as char);
                output.push(HEX[(byte & 15) as usize] as char);
            }
            value => output.push(value),
        }
    }
    output.push('"');
}

pub fn discover_json(root: &str) -> String {
    let mut output = String::new();
    match discover(Path::new(root)) {
        Ok(paths) => {
            output.push_str("{\"error\":null,\"paths\":[");
            for (index, path) in paths.iter().enumerate() {
                if index != 0 {
                    output.push(',');
                }
                quoted(&mut output, path);
            }
            output.push_str("]}");
        }
        Err(error) => {
            output.push_str("{\"error\":");
            quoted(&mut output, &error.to_string());
            output.push_str(",\"paths\":[]}");
        }
    }
    output
}
