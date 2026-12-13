# open-csv releases

Every push to `master` publishes a rolling `latest` release with prebuilt
binaries for all supported platforms plus the editor extensions.

## Install

```bash
curl -fsSL https://raw.githubusercontent.com/hieudoanm/open.csv/master/scripts/install.sh | sh
```

Or download a binary directly from the
[latest release](https://github.com/hieudoanm/open.csv/releases/latest):

| Asset | Platform |
| --- | --- |
| `cli-open-csv-x86_64-unknown-linux-gnu` | Linux x86_64 |
| `cli-open-csv-aarch64-unknown-linux-gnu` | Linux ARM64 |
| `cli-open-csv-aarch64-apple-darwin` | macOS Apple Silicon |
| `cli-open-csv-x86_64-apple-darwin` | macOS Intel |
| `cli-open-csv-x86_64-pc-windows-msvc.exe` | Windows x86_64 |
| `cli-open-csv-aarch64-pc-windows-msvc.exe` | Windows ARM64 |

## Build from source

```bash
git clone https://github.com/hieudoanm/open.csv
cd open.csv
cargo build --release -p open-csv-cli
```

Requires a stable Rust toolchain — no other dependencies.
