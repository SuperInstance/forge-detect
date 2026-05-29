# forge-detect

Input format detection and auto-decomposition for [ForgeFlux](https://github.com/SuperInstance).

When you don't know what kind of input you have, this crate sniffs the bytes and picks the right decomposer.

## Quick Start

```rust
use forge_detect::{FormatDetector, AutoDecomposer, InputFormat};

// Detect format from raw bytes
let input = br#"{"name": "Alice", "age": 30}"#;
let format = FormatDetector::detect(input);
assert_eq!(format, InputFormat::Json);

// Detect with filename/MIME hints
let format = FormatDetector::detect_with_hint(input, Some("data.csv"), None);

// Get confidence score
let confidence = FormatDetector::confidence(input, &InputFormat::Json);
assert!(confidence > 0.9);

// Auto-decompose into tiles
let tiles = AutoDecomposer::decompose(input).unwrap();
for tile in &tiles {
    println!("Tile {}: {:?}", tile.index, tile.format);
}
```

## Supported Formats

| Category | Formats |
|----------|---------|
| **Text** | Plain text, Markdown |
| **Tabular** | CSV, TSV |
| **Structured** | JSON, XML, HTML |
| **Subtitle** | SRT, VTT |
| **Audio** | WAV, MP3 |
| **Image** | PNG, JPEG |
| **Code** | Python, Rust, TypeScript, Go, C, Java |
| **Other** | Binary, Unknown |

## Detection Strategy

1. **Magic bytes** — binary formats (PNG, JPEG, WAV, MP3) detected by signature
2. **Binary heuristics** — null bytes or >30% non-printable characters
3. **Structural markers** — JSON (`{`/`[`), VTT (`WEBVTT`), SRT (timestamp pattern), XML/HTML (`<`)
4. **Delimiter analysis** — CSV (commas), TSV (tabs) with consistency checks
5. **Code keywords** — language-specific keyword scoring
6. **Markdown headings** — `#` / `##` patterns
7. **Fallback** — plain text

Hints (filename extension, MIME type) override content detection when provided.

## Decomposition

`AutoDecomposer` splits input into `GenericTile` chunks:

- **Text/Code/Markdown** → one tile per non-empty line
- **CSV/TSV** → one tile per row, with column metadata
- **JSON arrays** → one tile per element
- **JSON objects** → single tile
- **SRT/VTT** → one tile per subtitle block, with timestamp metadata
- **Binary/Audio/Image** → single tile with raw payload
- **XML/HTML** → single tile (whole document)

## Dependencies

- `serde` + `serde_json` — serialization
- `uuid` — unique tile IDs

## License

MIT
