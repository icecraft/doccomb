#[test]
fn node_types_declared() {
    let _h = Node::Header {
        level: 1,
        content: "Title".into(),
        source_span: LineCol { line: 1, column: 1 },
        provenance: Provenance::Parser,
    };
    let _t = Node::Table {
        caption: None,
        content: "".into(),
        source_span: LineCol { line: 5, column: 1 },
        provenance: Provenance::Parser,
    };
    let _c = Node::Caption {
        content: "Figure 1".into(),
        source_span: LineCol { line: 7, column: 1 },
        provenance: Provenance::Parser,
    };
    let _p = Node::Para {
        content: "This is a paragraph.".into(),
        source_span: LineCol { line: 10, column: 1 },
        provenance: Provenance::Parser,
    };
    let _l = Node::List {
        ordered: false,
        content: "- item 1\n- item 2".into(),
        source_span: LineCol { line: 12, column: 1 },
        provenance: Provenance::Parser,
    };
    let _li = Node::ListItem {
        content: "item 1".into(),
        source_span: LineCol { line: 12, column: 1 },
        provenance: Provenance::Parser,
    };
    let _cb = Node::CodeBlock {
        language: Some("rust".into()),
        content: "fn main() {}".into(),
        source_span: LineCol { line: 15, column: 1 },
        provenance: Provenance::Parser,
    };
    let _i = Node::Image {
        url: Some("fig1.png".into()),
        alt: Some("A diagram".into()),
        source_span: LineCol { line: 18, column: 1 },
        provenance: Provenance::Parser,
    };
    let _m = Node::Math {
        content: "E = mc^2".into(),
        source_span: LineCol { line: 20, column: 1 },
        provenance: Provenance::Parser,
    };
    let _ci = Node::Cite {
        key: "einstein1905".into(),
        source_span: LineCol { line: 22, column: 1 },
        provenance: Provenance::Parser,
    };
    let _d = Node::Div {
        class: Some("section".into()),
        content: "Section content".into(),
        source_span: LineCol { line: 24, column: 1 },
        provenance: Provenance::Parser,
    };
    let _bq = Node::BlockQuote {
        content: "> A quote".into(),
        source_span: LineCol { line: 26, column: 1 },
        provenance: Provenance::Parser,
    };
}

#[test]
fn document_graph_has_nodes_and_edges() {
    let graph = DocumentGraph {
        nodes: vec![Node::Header {
            level: 1,
            content: "Intro".into(),
            source_span: LineCol { line: 1, column: 1 },
            provenance: Provenance::Parser,
        }],
        edges: vec![Edge {
            src: "n1".into(),
            dst: "n2".into(),
            relation: "hasChild".into(),
        }],
    };
    assert_eq!(graph.nodes.len(), 1);
    assert_eq!(graph.edges.len(), 1);
}

#[test]
fn serializes_to_rfc0001_json() {
    let graph = DocumentGraph {
        nodes: vec![Node::Header {
            level: 1,
            content: "Title".into(),
            source_span: LineCol { line: 1, column: 1 },
            provenance: Provenance::Parser,
        }],
        edges: vec![],
    };
    let json = graph.to_rfc0001_json().unwrap();
    assert!(json.contains(r#""type":"Header""#));
    assert!(json.contains(r#""level":1"#));
    assert!(json.contains(r#""line":1"#));
    assert!(json.contains(r#""column":1"#));
}
