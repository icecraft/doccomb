use serde::{Serialize, Deserialize};

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub struct LineCol {
    pub line: u64,
    pub column: u64,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub enum Provenance {
    Parser,
    Rule(&'static str),
    Model(&'static str),
    Manual,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
#[serde(tag = "type", content = "content")]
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
pub struct DocumentGraph {
    pub nodes: Vec<Node>,
    pub edges: Vec<Edge>,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub struct Edge {
    pub src: String,
    pub dst: String,
    #[serde(rename = "rel")]
    pub relation: String,
}

impl DocumentGraph {
    pub fn to_rfc0001_json(&self) -> Result<String, serde_json::Error> {
        serde_json::to_string_pretty(self)
    }
}
