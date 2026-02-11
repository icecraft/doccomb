use serde::{Serialize, Deserialize};
use pyo3::prelude::*;

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
#[pyclass(from_py_object)]
pub struct LineCol {
    pub line: u64,
    pub column: u64,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
#[pyclass(from_py_object)]
pub enum Provenance {
    Parser(),
    Rule(String),
    Model(String),
    Manual(),
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
#[serde(tag = "type", content = "content")]
#[pyclass(from_py_object)]
pub enum Node {
    Header {
        level: u64,
        content: String,
        source_span: LineCol,
        provenance: Provenance,
    },
    Table {
        caption: Option<String>,
        content: String,
        source_span: LineCol,
        provenance: Provenance,
    },
    Caption {
        content: String,
        source_span: LineCol,
        provenance: Provenance,
    },
    Para {
        content: String,
        source_span: LineCol,
        provenance: Provenance,
    },
    List {
        ordered: bool,
        content: String,
        source_span: LineCol,
        provenance: Provenance,
    },
    ListItem {
        content: String,
        source_span: LineCol,
        provenance: Provenance,
    },
    CodeBlock {
        language: Option<String>,
        content: String,
        source_span: LineCol,
        provenance: Provenance,
    },
    Image {
        url: Option<String>,
        alt: Option<String>,
        source_span: LineCol,
        provenance: Provenance,
    },
    Math {
        content: String,
        source_span: LineCol,
        provenance: Provenance,
    },
    Cite {
        key: String,
        source_span: LineCol,
        provenance: Provenance,
    },
    Div {
        class: Option<String>,
        content: String,
        source_span: LineCol,
        provenance: Provenance,
    },
    BlockQuote {
        content: String,
        source_span: LineCol,
        provenance: Provenance,
    },
}

#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq)]
#[pyclass(from_py_object)]
pub struct DocumentGraph {
    pub nodes: Vec<Node>,
    pub edges: Vec<Edge>,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
#[pyclass(from_py_object)]
pub struct Edge {
    pub src: String,
    pub dst: String,
    #[serde(rename = "rel")]
    pub relation: String,
}

/// Convert DocumentGraph to Pandoc JSON format (internal implementation)
fn to_pandoc_json_impl(graph: &DocumentGraph) -> Result<String, serde_json::Error> {
    use serde_json::{json, Value};
    
    // Convert nodes to pandoc blocks
    let blocks: Vec<Value> = graph.nodes.iter()
        .filter_map(|node| node_to_pandoc_block(node))
        .collect();
    
    // Build metadata from provenance information
    let mut meta = serde_json::Map::new();
    
    // Collect provenance information
    let mut provenance_info = Vec::new();
    for node in &graph.nodes {
        if let Some(prov) = node_provenance_to_value(node) {
            provenance_info.push(prov);
        }
    }
    if !provenance_info.is_empty() {
        meta.insert("provenance".to_string(), json!(provenance_info));
    }
    
    // Build pandoc document structure
    let pandoc_doc = json!({
        "pandoc-api-version": [1, 22, 2],
        "meta": meta,
        "blocks": blocks
    });
    
    serde_json::to_string_pretty(&pandoc_doc)
}

impl DocumentGraph {
    pub fn to_rfc0001_json(&self) -> Result<String, serde_json::Error> {
        serde_json::to_string_pretty(self)
    }

    /// Convert DocumentGraph to Pandoc JSON format
    /// 
    /// This is the Rust API. For Python, use the `to_pandoc_json()` method
    /// exposed through PyO3.
    pub fn to_pandoc_json_rust(&self) -> Result<String, serde_json::Error> {
        to_pandoc_json_impl(self)
    }
}

/// Convert a doccomb Node to a Pandoc Block
fn node_to_pandoc_block(node: &Node) -> Option<serde_json::Value> {
    use serde_json::{json, Value};
    
    match node {
        Node::Header { level, content, .. } => {
            let inline_content = string_to_inline_content(content);
            Some(json!([
                "Header",
                *level as u64,
                json!([["", [], []], []]), // attrs: (id, classes, keyvals)
                inline_content
            ]))
        }
        Node::Para { content, .. } => {
            let inline_content = string_to_inline_content(content);
            Some(json!([
                "Para",
                inline_content
            ]))
        }
        Node::CodeBlock { language, content, .. } => {
            let attrs = if let Some(lang) = language {
                json!([["", [lang.clone()], []], []])
            } else {
                json!([["", [], []], []])
            };
            Some(json!([
                "CodeBlock",
                attrs,
                content.clone()
            ]))
        }
        Node::BlockQuote { content, .. } => {
            // BlockQuote contains blocks, so we need to convert content to blocks
            // For simplicity, we'll treat content as a paragraph
            let inline_content = string_to_inline_content(content);
            Some(json!([
                "BlockQuote",
                json!([
                    json!(["Para", inline_content])
                ])
            ]))
        }
        Node::List { ordered, content, .. } => {
            // Convert content string to list items
            // For simplicity, split by newlines and create items
            let items: Vec<Value> = content
                .lines()
                .filter(|line| !line.trim().is_empty())
                .map(|line| {
                    let inline_content = string_to_inline_content(&line.trim_start_matches("- ").trim_start_matches("* ").to_string());
                    json!([
                        json!(["Plain", inline_content])
                    ])
                })
                .collect();
            
            let list_type = if *ordered {
                json!([
                    "OrderedList",
                    json!([1, "Decimal", "Period"]), // list attributes
                    items
                ])
            } else {
                json!([
                    "BulletList",
                    items
                ])
            };
            Some(list_type)
        }
        Node::Table { caption, content, .. } => {
            // Pandoc tables are complex, we'll create a simple table structure
            let caption_inline = if let Some(cap) = caption {
                string_to_inline_content(cap)
            } else {
                vec![]
            };
            
            // Parse table rows from content (simplified)
            let rows: Vec<Value> = content
                .lines()
                .filter(|line| !line.trim().is_empty())
                .map(|line| {
                    let cells: Vec<Value> = line
                        .split('|')
                        .filter(|cell| !cell.trim().is_empty())
                        .map(|cell| {
                            let inline_content = string_to_inline_content(&cell.trim().to_string());
                            json!([
                                json!(["Plain", inline_content])
                            ])
                        })
                        .collect();
                    json!(cells)
                })
                .collect();
            
            if rows.is_empty() {
                return None;
            }
            
            // Create table structure
            Some(json!([
                "Table",
                json!([["", [], []], []]), // caption
                json!([caption_inline]), // caption content
                json!([json!(["AlignDefault", json!([1.0])])]), // column alignments
                json!([json!([0.0])]), // column widths
                json!([["", [], []], []]), // headers
                rows
            ]))
        }
        Node::Image { url, alt, .. } => {
            let url_str = url.as_ref().map(|s| s.as_str()).unwrap_or("");
            let alt_str = alt.as_ref().map(|s| s.as_str()).unwrap_or("");
            Some(json!([
                "Image",
                json!([["", [], []], []]), // attrs
                json!([
                    json!(["Str", alt_str])
                ]),
                json!([url_str, ""]) // target: [url, title]
            ]))
        }
        Node::Math { content, .. } => {
            // Math can be inline or display, we'll use inline by default
            Some(json!([
                "Math",
                json!(["InlineMath"]),
                content.clone()
            ]))
        }
        Node::Div { class, content, .. } => {
            let classes = if let Some(cls) = class {
                vec![cls.clone()]
            } else {
                vec![]
            };
            let inline_content = string_to_inline_content(content);
            Some(json!([
                "Div",
                json!([["", classes, []], []]),
                json!([
                    json!(["Para", inline_content])
                ])
            ]))
        }
        Node::Caption { content, .. } => {
            // Caption is typically part of a figure/table, we'll treat it as a paragraph
            let inline_content = string_to_inline_content(content);
            Some(json!([
                "Para",
                inline_content
            ]))
        }
        Node::ListItem { content, .. } => {
            // ListItem is typically part of a List, we'll treat it as a paragraph
            let inline_content = string_to_inline_content(content);
            Some(json!([
                "Para",
                inline_content
            ]))
        }
        Node::Cite { key, .. } => {
            // Citation reference
            Some(json!([
                "Para",
                json!([
                    json!(["Cite", json!([json!([json!(["Citation", key.clone(), json!([["", [], []]]), json!([["AuthorInText"]])])])]), json!([json!(["Str", format!("[@{}]", key)])])])
                ])
            ]))
        }
    }
}

/// Convert a string to Pandoc Inline content
fn string_to_inline_content(text: &str) -> Vec<serde_json::Value> {
    use serde_json::json;
    
    if text.is_empty() {
        return vec![];
    }
    
    // Simple conversion: split by spaces and create Str elements
    // For more complex parsing, you might want to handle markdown, etc.
    text.split_whitespace()
        .flat_map(|word| {
            let mut result = vec![json!(["Str", word])];
            result.push(json!(["Space"]));
            result
        })
        .collect::<Vec<_>>()
        .into_iter()
        .take(text.split_whitespace().count() * 2 - 1) // Remove last space
        .collect()
}

/// Extract provenance information from a node
fn node_provenance_to_value(node: &Node) -> Option<serde_json::Value> {
    use serde_json::json;
    
    let provenance = match node {
        Node::Header { provenance, .. } => provenance,
        Node::Table { provenance, .. } => provenance,
        Node::Caption { provenance, .. } => provenance,
        Node::Para { provenance, .. } => provenance,
        Node::List { provenance, .. } => provenance,
        Node::ListItem { provenance, .. } => provenance,
        Node::CodeBlock { provenance, .. } => provenance,
        Node::Image { provenance, .. } => provenance,
        Node::Math { provenance, .. } => provenance,
        Node::Cite { provenance, .. } => provenance,
        Node::Div { provenance, .. } => provenance,
        Node::BlockQuote { provenance, .. } => provenance,
    };
    
    match provenance {
        Provenance::Parser() => Some(json!({"type": "Parser"})),
        Provenance::Rule(name) => Some(json!({"type": "Rule", "name": name})),
        Provenance::Model(name) => Some(json!({"type": "Model", "name": name})),
        Provenance::Manual() => Some(json!({"type": "Manual"})),
    }
}

#[pymethods]
impl DocumentGraph {
    #[new]
    fn new() -> Self {
        DocumentGraph::default()
    }

    #[staticmethod]
    fn from_nodes_and_edges(nodes: Vec<Node>, edges: Vec<Edge>) -> Self {
        DocumentGraph { nodes, edges }
    }

    fn to_json(&self) -> PyResult<String> {
        serde_json::to_string_pretty(self)
            .map_err(|e| pyo3::exceptions::PyValueError::new_err(e.to_string()))
    }

    fn to_pandoc_json(&self) -> PyResult<String> {
        to_pandoc_json_impl(self)
            .map_err(|e| pyo3::exceptions::PyValueError::new_err(e.to_string()))
    }
}

#[pymodule]
fn doccomb(_py: Python, m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_class::<DocumentGraph>()?;
    m.add_class::<Node>()?;
    m.add_class::<Edge>()?;
    m.add_class::<LineCol>()?;
    m.add_class::<Provenance>()?;
    Ok(())
}
