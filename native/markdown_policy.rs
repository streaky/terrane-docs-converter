use markdown::mdast::Node;

fn options() -> markdown::ParseOptions {
    let mut options = markdown::ParseOptions::default();
    options.constructs.gfm_strikethrough = true;
    options.constructs.gfm_table = true;
    options
}
fn unsafe_url(url: &str) -> bool {
    let normalized = url.trim().to_ascii_lowercase();
    if normalized.bytes().any(|b| b < 0x20 || b == 0x7f) || normalized.contains('\\') {
        return true;
    }
    let first = normalized.split(['/', '#', '?']).next().unwrap_or("");
    if let Some((scheme, _)) = first.split_once(':') {
        if !matches!(scheme, "http" | "https" | "mailto") {
            return true;
        }
    }
    let path = normalized.split(['#', '?']).next().unwrap_or("");
    path.ends_with(".yaml") || path.ends_with(".yml")
}
fn inspect(node: &Node, allow_code: bool, legacy: bool) -> Option<&'static str> {
    match node {
        Node::Html(_) => return Some("raw HTML is not allowed in prose"),
        Node::Heading(_) if !legacy => return Some("use a section, not a Markdown heading"),
        Node::Code(_) if !allow_code && !legacy => {
            return Some("use a grammar or illustrative example, not a prose code block");
        }
        Node::Image(_) | Node::ImageReference(_) if !legacy => {
            return Some("use an image block, not Markdown image syntax");
        }
        Node::Table(_) if !legacy => return Some("use a table block, not a Markdown table"),
        Node::Link(link) if unsafe_url(&link.url) => {
            return Some("unsafe Markdown URL or link to YAML source");
        }
        Node::Definition(definition) if unsafe_url(&definition.url) => {
            return Some("unsafe Markdown reference URL or link to YAML source");
        }
        _ => {}
    }
    if let Some(children) = node.children() {
        for child in children {
            if let Some(p) = inspect(child, allow_code, legacy) {
                return Some(p);
            }
        }
    }
    None
}
fn parse(source: &str) -> Result<Node, String> {
    markdown::to_mdast(source, &options()).map_err(|e| e.to_string())
}
fn problem_for(source: &str, allow_code: bool, legacy: bool) -> String {
    match parse(source) {
        Ok(tree) => inspect(&tree, allow_code, legacy).unwrap_or("").to_owned(),
        Err(e) => e,
    }
}
pub fn problem(source: &str) -> String {
    problem_for(source, false, false)
}
pub fn problem_allow_code(source: &str) -> String {
    problem_for(source, true, false)
}
pub fn legacy_problem(source: &str) -> String {
    problem_for(source, true, true)
}
pub fn html(source: &str) -> String {
    // Legacy images have already been opened beneath the publication root and
    // rewritten to validated image data URLs. Keep those without relaxing link
    // protocol filtering or allowing authored HTML.
    markdown::to_html_with_options(
        source,
        &markdown::Options {
            parse: options(),
            compile: markdown::CompileOptions {
                allow_any_img_src: true,
                ..markdown::CompileOptions::default()
            },
            ..markdown::Options::default()
        },
    )
    .expect("validated CommonMark without MDX callbacks cannot fail")
}
pub fn ast_metadata(source: &str) -> String {
    fn reference_key(value: &str) -> String {
        value
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ")
            .to_lowercase()
    }
    fn heading_text(source: &str, start: usize, end: usize) -> String {
        let fragment = source[start..end].trim();
        if fragment.starts_with('#') {
            let title = fragment.trim_start_matches('#').trim();
            let before_closer = title.trim_end_matches('#');
            if before_closer.ends_with(char::is_whitespace) {
                before_closer.trim_end().to_owned()
            } else {
                title.to_owned()
            }
        } else {
            let (title, _) = fragment.rsplit_once('\n').unwrap_or((fragment, ""));
            title.trim().to_owned()
        }
    }
    fn walk(
        node: &Node,
        source: &str,
        depth: usize,
        codes: &mut Vec<(usize, usize)>,
        headings: &mut Vec<(usize, String, usize, usize)>,
        images: &mut Vec<(usize, usize, String, String, String)>,
        definitions: &std::collections::HashMap<String, (String, String)>,
    ) {
        match node {
            Node::Code(n) => {
                if let Some(p) = &n.position {
                    codes.push((p.start.offset as usize, p.end.offset as usize));
                }
            }
            Node::InlineCode(n) => {
                if let Some(p) = &n.position {
                    codes.push((p.start.offset as usize, p.end.offset as usize));
                }
            }
            Node::Heading(n) if depth == 1 => {
                if let Some(p) = &n.position {
                    headings.push((
                        n.depth as usize,
                        heading_text(source, p.start.offset, p.end.offset),
                        p.start.offset,
                        p.end.offset,
                    ));
                }
            }
            Node::Image(n) => {
                if let Some(p) = &n.position {
                    images.push((
                        p.start.offset as usize,
                        p.end.offset as usize,
                        n.url.clone(),
                        n.alt.clone(),
                        n.title.clone().unwrap_or_default(),
                    ));
                }
            }
            Node::ImageReference(n) => {
                if let Some(p) = &n.position {
                    let (url, title) = definitions
                        .get(&reference_key(&n.identifier))
                        .cloned()
                        .unwrap_or_default();
                    images.push((
                        p.start.offset as usize,
                        p.end.offset as usize,
                        url,
                        n.alt.clone(),
                        title,
                    ));
                }
            }
            _ => {}
        }
        if let Some(children) = node.children() {
            for child in children {
                walk(
                    child,
                    source,
                    depth + 1,
                    codes,
                    headings,
                    images,
                    definitions,
                );
            }
        }
    }
    let mut codes = Vec::new();
    let mut headings = Vec::new();
    let mut images = Vec::new();
    let mut definitions = std::collections::HashMap::new();
    if let Ok(tree) = parse(source) {
        fn collect(
            node: &Node,
            definitions: &mut std::collections::HashMap<String, (String, String)>,
        ) {
            if let Node::Definition(definition) = node {
                definitions.insert(
                    reference_key(&definition.identifier),
                    (
                        definition.url.clone(),
                        definition.title.clone().unwrap_or_default(),
                    ),
                );
            }
            if let Some(children) = node.children() {
                for child in children {
                    collect(child, definitions);
                }
            }
        }
        collect(&tree, &mut definitions);
        walk(
            &tree,
            source,
            0,
            &mut codes,
            &mut headings,
            &mut images,
            &definitions,
        );
    }
    let mut out = String::from("{\"code\":[");
    for (i, (start, end)) in codes.iter().enumerate() {
        if i > 0 {
            out.push(',');
        }
        out.push_str(&format!("[{start},{end}]"));
    }
    out.push_str("],\"headings\":[");
    for (i, (level, text, start, end)) in headings.iter().enumerate() {
        if i > 0 {
            out.push(',');
        }
        out.push_str(&format!("{{\"level\":{level},\"text\":"));
        crate::record_sources::quoted(&mut out, text);
        out.push_str(&format!(",\"start\":{start},\"end\":{end}}}"));
    }
    out.push_str("],\"images\":[");
    for (i, (start, end, url, alt, title)) in images.iter().enumerate() {
        if i > 0 {
            out.push(',');
        }
        out.push_str(&format!("{{\"start\":{start},\"end\":{end},\"url\":"));
        crate::record_sources::quoted(&mut out, url);
        out.push_str(",\"alt\":");
        crate::record_sources::quoted(&mut out, alt);
        out.push_str(",\"title\":");
        crate::record_sources::quoted(&mut out, title);
        out.push('}');
    }
    out.push_str("]}");
    out
}
