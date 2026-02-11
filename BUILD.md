# 打包 Python Package 指南

## 前置要求

1. 安装 Rust: https://www.rust-lang.org/tools/install
2. 安装 Python 3.8+
3. 安装 maturin:
   ```bash
   pip install maturin
   ```

## 开发模式安装

在开发时，可以使用 `maturin develop` 来安装包（可编辑模式）：

```bash
maturin develop
```

这会将 Rust 代码编译并安装到当前的 Python 环境中，代码修改后会自动重新编译。

## 构建 Wheel 包

### 本地构建

```bash
# 构建当前平台的 wheel
maturin build --release

# 构建的文件会在 target/wheels/ 目录中
```

### 多平台构建（使用 Docker）

```bash
# 构建 Linux wheel（manylinux）
maturin build --release --manylinux 2014

# 构建 macOS wheel（需要 macOS 系统）
maturin build --release --target universal2-apple-darwin

# 构建 Windows wheel（需要 Windows 系统或交叉编译）
maturin build --release --target x86_64-pc-windows-msvc
```

## 安装构建的包

```bash
pip install target/wheels/doccomb-*.whl
```

## 发布到 PyPI

### 测试发布（TestPyPI）

```bash
# 先发布到 TestPyPI 测试
maturin publish --repository testpypi
```

### 正式发布

```bash
# 发布到 PyPI
maturin publish
```

注意：发布前需要：
1. 在 PyPI 上注册账号
2. 创建 API token
3. 配置 credentials（使用 `maturin login` 或设置环境变量）

## 项目结构说明

```
doccomb/
├── Cargo.toml          # Rust 项目配置
├── pyproject.toml      # Python 包配置（maturin）
├── src/
│   └── lib.rs          # Rust 源代码（包含 PyO3 绑定）
├── python/
│   └── __init__.py     # Python 包初始化文件
└── tests/              # Rust 测试
```

## 验证安装

安装后可以测试：

```python
import doccomb

# 创建对象
graph = doccomb.DocumentGraph()
print(graph)

# 创建节点
header = doccomb.Node.Header(
    level=1,
    content="Test",
    source_span=doccomb.LineCol(line=1, column=1),
    provenance=doccomb.Provenance.Parser()
)
print(header)
```

## 常见问题

### 1. 编译错误

确保 Rust 工具链已正确安装：
```bash
rustc --version
cargo --version
```

### 2. Python 版本不匹配

确保 Python 版本 >= 3.8：
```bash
python --version
```

### 3. 模块导入错误

确保已正确安装：
```bash
pip list | grep doccomb
```

如果使用开发模式安装，确保在正确的虚拟环境中。

