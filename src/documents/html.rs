use scraper::{Html, Node};

pub(super) fn normalize(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

pub(super) fn extract_text(html: &str) -> String {
    let document = Html::parse_document(html);
    let mut text = String::new();
    for node in document.tree.root().descendants() {
        let excluded = node.ancestors().any(|parent| {
            matches!(parent.value(), Node::Element(e)
                if matches!(e.name(), "head" | "script" | "style" | "noscript"))
        });
        if excluded {
            continue;
        }
        match node.value() {
            Node::Text(value) => text.push_str(&value.text),
            Node::Element(element)
                if matches!(
                    element.name(),
                    "p" | "div"
                        | "br"
                        | "li"
                        | "h1"
                        | "h2"
                        | "h3"
                        | "h4"
                        | "h5"
                        | "h6"
                        | "section"
                        | "article"
                        | "blockquote"
                        | "tr"
                        | "td"
                ) =>
            {
                text.push(' ');
            }
            _ => {}
        }
    }
    normalize(&text)
}
