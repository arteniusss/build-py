# build-py

A minimal crate that generates Rust code using Python.

## Usage

### 1. Add the dependency

Via Cargo:

```bash
cargo add --build build-py
```

Or manually, in `Cargo.toml`:

```toml
[build-dependencies]
build-py = "0.1"
```

### 2. Create `scripts/build.py`

```python
from os import environ

OUTPUT = environ["BUILDPY_OUTPUT"]

def main():
    generated_code = r"""
        pub mod greeting {
            pub fn hello(name: &str) -> String {
                format!("Hello, {}!", name)
            }
        }
    """

    with open(OUTPUT, "w", encoding="utf-8") as f:
        f.write(generated_code)

if __name__ == "__main__":
    main()
```

Or, with the `auto-gen` feature enabled:

```python
def greeting():
    return """
        pub fn hello(name: &str) -> String {
            format!("Hello, {}!", name)
        }
    """
```

### 3. Call `build()` from `build.rs`

```rust
fn main() {
    build_py::build().unwrap();
}
```

### 4. Include and use the generated code

```rust
include!(concat!(env!("OUT_DIR"), "/generated.rs"));

fn main() {
    println!("{}", greeting::hello("world")); // Hello, world!
}
```

## Requirements

- Python 3.14+

## Script rules

When `auto-gen` is **disabled**:

- The script runs as `__main__`.
- All writing of generated code to files must be done manually.

When `auto-gen` is **enabled**:

- The script is **not** run as `__main__`.
- Every public top-level function in `build.py` is treated as a **module generator**: it must take no required parameters and return a value implementing `__str__`.
- A generator produces exactly one module.
- The generator's name becomes the module name, and its return value becomes the module's content.
- If the desired module name is a Python keyword or any name you do not want to shadow, you can append a single trailing underscore (e.g., `class_`, `random_`); the crate strips exactly one trailing `_` from the final module name.

In any case, two environment variables are passed to the Python script — `BUILDPY_SCRIPT` and `BUILDPY_OUTPUT` — holding **absolute** paths, even if they were not set (in which case [defaults](#configuration) are used) or were set as relative paths. Additionally, Cargo environment variables such as `OUT_DIR`, `CARGO_MANIFEST_DIR`, etc. are inherited and are also available in the script.

## Configuration

| Variable | Default | Description |
| --- | --- | --- |
| `BUILDPY_PYTHON` | `python3` (must be in `PATH`) | Path to the Python interpreter. |
| `BUILDPY_SCRIPT` | `scripts/build.py` | Path to the Python script to execute, relative to the crate root. |
| `BUILDPY_OUTPUT` | `generated.rs` | Path for the generated Rust file, relative to `$OUT_DIR`. |
| `BUILDPY_STDOUT` | unset (inherits the parent's stdout) | Where to redirect stdout. |
| `BUILDPY_STDERR` | unset (inherits the parent's stderr) | Where to redirect stderr. |

## Features

| Feature | Default | Description |
| --- | --- | --- |
| `color` | on | Colorize Python errors in the terminal. |
| `format` | on | Format generated Rust with `rustfmt` (must be in `PATH`). |
| `auto-gen` | off | Automatically generate the Rust file from functions. See [script rules](#script-rules) for details. |

## License

MIT — see [LICENSE](LICENSE) for details.
