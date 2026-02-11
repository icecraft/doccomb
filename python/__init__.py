"""
doccomb - A semantic document graph library for Python

This module provides Python bindings for the doccomb Rust library,
allowing you to work with document graphs in Python.
"""

__version__ = "0.1.0"

# Maturin automatically handles the import of the Rust extension module.
# When the package is installed, the extension module (compiled from Rust)
# is available directly. The python/ directory contents are included
# in the wheel, and this __init__.py becomes the package's __init__.py.
#
# The extension module is named 'doccomb' (matching module-name in pyproject.toml)
# and is automatically imported by maturin during the build process.
