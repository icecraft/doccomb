# doccomb

A semantic document graph library for Python, built with Rust and PyO3.

## Installation

### From Source

```bash
# Install maturin
pip install maturin

# Build and install in development mode
maturin develop

# Or build a wheel
maturin build --release
pip install target/wheels/doccomb-*.whl
```

### From PyPI (after publishing)

```bash
pip install doccomb
```

## Usage

```python
import doccomb

# Create a document graph
graph = doccomb.DocumentGraph()

# Create nodes
header = doccomb.Node.Header(
    level=1,
    content="Title",
    source_span=doccomb.LineCol(line=1, column=1),
    provenance=doccomb.Provenance.Parser()
)

# Add nodes to graph
graph.nodes.append(header)

# Serialize to JSON
json_str = graph.to_json()
print(json_str)
```

## Development

```bash
# Run tests
cargo test

# Build for Python
maturin develop

# Run Python tests
python -m pytest
```

## Building Distribution Packages

```bash
# Build wheel
maturin build --release

# Build for multiple platforms (requires Docker)
maturin build --release --manylinux 2014

# Publish to PyPI
maturin publish
```

