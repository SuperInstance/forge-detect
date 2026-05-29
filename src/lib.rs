use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum InputFormat {
    Text,
    Csv,
    Tsv,
    Json,
    Xml,
    Html,
    Markdown,
    Srt,
    Vtt,
    WavAudio,
    Mp3Audio,
    PngImage,
    JpegImage,
    PythonCode,
    RustCode,
    TypeScriptCode,
    GoCode,
    CCode,
    JavaCode,
    SensorData,
    Binary,
    Unknown,
}

impl std::fmt::Display for InputFormat {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            InputFormat::Text => write!(f, "Text"),
            InputFormat::Csv => write!(f, "CSV"),
            InputFormat::Tsv => write!(f, "TSV"),
            InputFormat::Json => write!(f, "JSON"),
            InputFormat::Xml => write!(f, "XML"),
            InputFormat::Html => write!(f, "HTML"),
            InputFormat::Markdown => write!(f, "Markdown"),
            InputFormat::Srt => write!(f, "SRT"),
            InputFormat::Vtt => write!(f, "VTT"),
            InputFormat::WavAudio => write!(f, "WAV"),
            InputFormat::Mp3Audio => write!(f, "MP3"),
            InputFormat::PngImage => write!(f, "PNG"),
            InputFormat::JpegImage => write!(f, "JPEG"),
            InputFormat::PythonCode => write!(f, "Python"),
            InputFormat::RustCode => write!(f, "Rust"),
            InputFormat::TypeScriptCode => write!(f, "TypeScript"),
            InputFormat::GoCode => write!(f, "Go"),
            InputFormat::CCode => write!(f, "C"),
            InputFormat::JavaCode => write!(f, "Java"),
            InputFormat::SensorData => write!(f, "SensorData"),
            InputFormat::Binary => write!(f, "Binary"),
            InputFormat::Unknown => write!(f, "Unknown"),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GenericTile {
    pub id: Uuid,
    pub format: InputFormat,
    pub index: u64,
    pub payload: Vec<u8>,
    pub text_content: Option<String>,
    pub meta: HashMap<String, String>,
}

pub struct FormatDetector;

impl FormatDetector {
    /// Detect the format of raw input bytes.
    pub fn detect(input: &[u8]) -> InputFormat {
        if input.is_empty() {
            return InputFormat::Unknown;
        }

        // Check binary signatures first (most reliable)
        if input.len() >= 8 {
            // PNG: 89 50 4E 47 0D 0A 1A 0A
            if input.starts_with(&[0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A]) {
                return InputFormat::PngImage;
            }
        }

        if input.len() >= 4 {
            // JPEG: FF D8 FF
            if input.starts_with(&[0xFF, 0xD8, 0xFF]) {
                return InputFormat::JpegImage;
            }
            // RIFF (WAV)
            if input.starts_with(b"RIFF") {
                return InputFormat::WavAudio;
            }
        }

        // MP3: ID3 tag or sync word 0xFF 0xFB / 0xFF 0xF3 / 0xFF 0xF2
        if input.len() >= 3 && (input.starts_with(b"ID3") || (input[0] == 0xFF && (input[1] & 0xE0) == 0xE0)) {
            return InputFormat::Mp3Audio;
        }

        // Check for binary content (null bytes or high ratio of non-printable)
        if Self::is_binary(input) {
            return InputFormat::Binary;
        }

        // Text-based detection
        let text = String::from_utf8_lossy(input);
        let trimmed = text.trim();

        if trimmed.is_empty() {
            return InputFormat::Unknown;
        }

        // VTT: starts with "WEBVTT"
        if trimmed.starts_with("WEBVTT") {
            return InputFormat::Vtt;
        }

        // JSON: starts with { or [
        if trimmed.starts_with('{') || trimmed.starts_with('[') {
            if serde_json::from_str::<serde_json::Value>(trimmed).is_ok() {
                return InputFormat::Json;
            }
        }

        // SRT: pattern \d+\n\d{2}:\d{2}:\d{2},\d{3} -->
        if Self::looks_like_srt(trimmed) {
            return InputFormat::Srt;
        }

        // CSV vs TSV
        if let Some(fmt) = Self::detect_delimited(trimmed) {
            return fmt;
        }

        // XML vs HTML
        if trimmed.starts_with('<') {
            let lower = trimmed.to_lowercase();
            if lower.contains("<!doctype html") || lower.contains("<html") {
                return InputFormat::Html;
            }
            return InputFormat::Xml;
        }

        // Code detection (before markdown, as code can have # comments)
        if let Some(fmt) = Self::detect_code(trimmed) {
            return fmt;
        }

        // Markdown: has # headings
        if Self::looks_like_markdown(trimmed) {
            return InputFormat::Markdown;
        }

        InputFormat::Text
    }

    /// Detect with optional filename and MIME hints.
    pub fn detect_with_hint(input: &[u8], filename: Option<&str>, mime: Option<&str>) -> InputFormat {
        // Try MIME hint first
        if let Some(m) = mime {
            if let Some(fmt) = Self::from_mime(m) {
                return fmt;
            }
        }

        // Try filename extension
        if let Some(name) = filename {
            if let Some(fmt) = Self::from_extension(name) {
                return fmt;
            }
        }

        // Fall back to content detection
        Self::detect(input)
    }

    /// Compute a confidence score (0.0–1.0) for how well the input matches a format.
    pub fn confidence(input: &[u8], format: &InputFormat) -> f64 {
        if input.is_empty() {
            return if *format == InputFormat::Unknown { 1.0 } else { 0.0 };
        }

        let detected = Self::detect(input);
        if detected == *format {
            // Boost confidence based on format reliability
            match detected {
                // Magic-byte formats are very reliable
                InputFormat::PngImage | InputFormat::JpegImage | InputFormat::WavAudio | InputFormat::Mp3Audio => 0.99,
                // Structural formats are quite reliable
                InputFormat::Json | InputFormat::Vtt | InputFormat::Xml | InputFormat::Html => 0.95,
                // Delimited formats depend on consistency
                InputFormat::Csv | InputFormat::Tsv => 0.85,
                // Pattern-based formats
                InputFormat::Srt => 0.85,
                // Code detection is heuristic
                InputFormat::PythonCode | InputFormat::RustCode | InputFormat::TypeScriptCode
                | InputFormat::GoCode | InputFormat::CCode | InputFormat::JavaCode => 0.75,
                // Markdown is heuristic
                InputFormat::Markdown => 0.70,
                // Plain text / binary / unknown are low-confidence matches
                InputFormat::Text => 0.50,
                InputFormat::Binary => 0.80,
                InputFormat::Unknown => 0.30,
                InputFormat::SensorData => 0.60,
            }
        } else {
            0.0
        }
    }

    // --- Private helpers ---

    fn is_binary(input: &[u8]) -> bool {
        if input.is_empty() {
            return false;
        }
        let check_len = std::cmp::min(input.len(), 8192);
        let non_printable = input[..check_len]
            .iter()
            .filter(|&&b| b == 0 || (b < 0x20 && b != b'\n' && b != b'\r' && b != b'\t'))
            .count();
        (non_printable as f64 / check_len as f64) > 0.30
    }

    fn looks_like_srt(text: &str) -> bool {
        let _re = regex_lite_no_std();
        // Check for pattern: a number line followed by timestamp line
        for line in text.lines().take(10) {
            let line = line.trim();
            if line.chars().all(|c| c.is_ascii_digit()) && !line.is_empty() {
                // Next line should be timestamp
                if let Some(ts_line) = text.lines().skip_while(|l| l.trim() != line).nth(1) {
                    if ts_line.contains("-->") && ts_line.contains(':') && ts_line.contains(',') {
                        return true;
                    }
                }
            }
        }
        false
    }

    fn detect_delimited(text: &str) -> Option<InputFormat> {
        let mut lines = text.lines().take(20);
        let first = lines.next()?;

        let comma_count = first.matches(',').count();
        let tab_count = first.matches('\t').count();

        if comma_count == 0 && tab_count == 0 {
            return None;
        }

        // Prefer TSV if tabs present and consistent
        if tab_count > 0 {
            let expected = tab_count;
            let consistent = lines.all(|l| l.matches('\t').count() == expected || l.trim().is_empty());
            if consistent && expected >= 1 {
                return Some(InputFormat::Tsv);
            }
        }

        // CSV
        if comma_count > 0 {
            let expected = comma_count;
            // Re-create iterator since we consumed some
            let mut lines = text.lines().take(20);
            lines.next(); // skip header
            let consistent = lines.all(|l| l.matches(',').count() == expected || l.trim().is_empty());
            if consistent && expected >= 1 {
                return Some(InputFormat::Csv);
            }
        }

        None
    }

    fn detect_code(text: &str) -> Option<InputFormat> {
        let lines: Vec<&str> = text.lines().take(30).collect();
        let text_block = lines.join("\n");
        let _lower = text_block.to_lowercase();

        // Rust: fn, let, impl, use, pub, mod
        let rust_score = Self::keyword_score(&text_block, &["fn ", "let ", "impl ", "use ", "pub ", "mod "]);
        // Python: def, import, class, elif, self
        let py_score = Self::keyword_score(&text_block, &["def ", "import ", "class ", "elif ", "self."]);
        // Java: public class, System.out, void, extends
        let java_score = Self::keyword_score(&text_block, &["public class ", "System.out", "private ", "extends ", "implements "]);
        // Go: func, package, fmt., :=, go func
        let go_score = Self::keyword_score(&text_block, &["func ", "package ", "fmt.", ":=", "go func"]);
        // TypeScript: interface, const, : string, =>, import
        let ts_score = Self::keyword_score(&text_block, &["interface ", ": string", " => ", "const ", "export "]);
        // C: #include, int main, printf, malloc
        let c_score = Self::keyword_score(&text_block, &["#include", "int main", "printf(", "malloc(", "->"]);

        let scores = [
            (rust_score, InputFormat::RustCode),
            (py_score, InputFormat::PythonCode),
            (java_score, InputFormat::JavaCode),
            (go_score, InputFormat::GoCode),
            (ts_score, InputFormat::TypeScriptCode),
            (c_score, InputFormat::CCode),
        ];

        let best = scores.iter().max_by_key(|(s, _)| *s)?;
        if best.0 >= 2 {
            return Some(best.1.clone());
        }
        None
    }

    fn keyword_score(text: &str, keywords: &[&str]) -> usize {
        keywords.iter().filter(|k| text.contains(*k)).count()
    }

    fn looks_like_markdown(text: &str) -> bool {
        let mut heading_count = 0;
        for line in text.lines().take(30) {
            let trimmed = line.trim();
            if trimmed.starts_with("# ") || trimmed.starts_with("## ") || trimmed.starts_with("### ") {
                heading_count += 1;
            }
        }
        heading_count >= 1
    }

    fn from_extension(filename: &str) -> Option<InputFormat> {
        let ext = filename.rsplit('.').next()?.to_lowercase();
        Some(match ext.as_str() {
            "csv" => InputFormat::Csv,
            "tsv" => InputFormat::Tsv,
            "json" => InputFormat::Json,
            "xml" => InputFormat::Xml,
            "html" | "htm" => InputFormat::Html,
            "md" | "markdown" => InputFormat::Markdown,
            "srt" => InputFormat::Srt,
            "vtt" => InputFormat::Vtt,
            "wav" => InputFormat::WavAudio,
            "mp3" => InputFormat::Mp3Audio,
            "png" => InputFormat::PngImage,
            "jpg" | "jpeg" => InputFormat::JpegImage,
            "py" => InputFormat::PythonCode,
            "rs" => InputFormat::RustCode,
            "ts" | "tsx" => InputFormat::TypeScriptCode,
            "go" => InputFormat::GoCode,
            "c" | "h" => InputFormat::CCode,
            "java" => InputFormat::JavaCode,
            "txt" => InputFormat::Text,
            _ => return None,
        })
    }

    fn from_mime(mime: &str) -> Option<InputFormat> {
        Some(match mime {
            "text/csv" => InputFormat::Csv,
            "text/tab-separated-values" => InputFormat::Tsv,
            "application/json" => InputFormat::Json,
            "application/xml" | "text/xml" => InputFormat::Xml,
            "text/html" => InputFormat::Html,
            "text/markdown" => InputFormat::Markdown,
            "text/plain" => InputFormat::Text,
            "audio/wav" | "audio/x-wav" => InputFormat::WavAudio,
            "audio/mpeg" => InputFormat::Mp3Audio,
            "image/png" => InputFormat::PngImage,
            "image/jpeg" => InputFormat::JpegImage,
            _ => return None,
        })
    }
}

/// A placeholder so SRT detection compiles without regex dependency.
/// We do manual pattern matching instead.
fn regex_lite_no_std() {}

pub struct AutoDecomposer;

impl AutoDecomposer {
    /// Auto-detect format and decompose into tiles.
    pub fn decompose(input: &[u8]) -> Result<Vec<GenericTile>, String> {
        let format = FormatDetector::detect(input);
        Self::decompose_with_format(input, format)
    }

    /// Decompose input with a known format into tiles.
    pub fn decompose_with_format(input: &[u8], format: InputFormat) -> Result<Vec<GenericTile>, String> {
        match format {
            InputFormat::Text | InputFormat::Markdown => Self::decompose_lines(&format, input),
            InputFormat::Csv => Self::decompose_csv(input),
            InputFormat::Tsv => Self::decompose_tsv(input),
            InputFormat::Json => Self::decompose_json(input),
            InputFormat::Srt => Self::decompose_srt(input),
            InputFormat::Vtt => Self::decompose_vtt(input),
            InputFormat::Xml | InputFormat::Html => Self::decompose_whole(&format, input),
            InputFormat::PythonCode
            | InputFormat::RustCode
            | InputFormat::TypeScriptCode
            | InputFormat::GoCode
            | InputFormat::CCode
            | InputFormat::JavaCode => Self::decompose_lines(&format, input),
            InputFormat::WavAudio
            | InputFormat::Mp3Audio
            | InputFormat::PngImage
            | InputFormat::JpegImage
            | InputFormat::Binary => {
                Ok(vec![GenericTile {
                    id: Uuid::new_v4(),
                    format: format.clone(),
                    index: 0,
                    payload: input.to_vec(),
                    text_content: None,
                    meta: HashMap::new(),
                }])
            }
            InputFormat::SensorData => Self::decompose_whole(&format, input),
            InputFormat::Unknown => Err("Cannot decompose unknown format".into()),
        }
    }

    fn make_tile(format: &InputFormat, index: u64, payload: &[u8], meta: HashMap<String, String>) -> GenericTile {
        let text_content = String::from_utf8(payload.to_vec()).ok();
        GenericTile {
            id: Uuid::new_v4(),
            format: format.clone(),
            index,
            payload: payload.to_vec(),
            text_content,
            meta,
        }
    }

    fn decompose_lines(format: &InputFormat, input: &[u8]) -> Result<Vec<GenericTile>, String> {
        let text = String::from_utf8(input.to_vec()).map_err(|e| e.to_string())?;
        let mut tiles = Vec::new();
        for (i, line) in text.lines().enumerate() {
            if !line.trim().is_empty() {
                tiles.push(Self::make_tile(format, i as u64, line.as_bytes(), HashMap::new()));
            }
        }
        if tiles.is_empty() {
            tiles.push(Self::make_tile(format, 0, input, HashMap::new()));
        }
        Ok(tiles)
    }

    fn decompose_csv(input: &[u8]) -> Result<Vec<GenericTile>, String> {
        let text = String::from_utf8(input.to_vec()).map_err(|e| e.to_string())?;
        let mut tiles = Vec::new();
        for (i, line) in text.lines().enumerate() {
            if line.trim().is_empty() {
                continue;
            }
            let mut meta = HashMap::new();
            if i == 0 {
                meta.insert("row_type".into(), "header".into());
            }
            meta.insert("columns".into(), format!("{}", line.matches(',').count() + 1));
            tiles.push(Self::make_tile(&InputFormat::Csv, i as u64, line.as_bytes(), meta));
        }
        Ok(tiles)
    }

    fn decompose_tsv(input: &[u8]) -> Result<Vec<GenericTile>, String> {
        let text = String::from_utf8(input.to_vec()).map_err(|e| e.to_string())?;
        let mut tiles = Vec::new();
        for (i, line) in text.lines().enumerate() {
            if line.trim().is_empty() {
                continue;
            }
            let mut meta = HashMap::new();
            if i == 0 {
                meta.insert("row_type".into(), "header".into());
            }
            meta.insert("columns".into(), format!("{}", line.matches('\t').count() + 1));
            tiles.push(Self::make_tile(&InputFormat::Tsv, i as u64, line.as_bytes(), meta));
        }
        Ok(tiles)
    }

    fn decompose_json(input: &[u8]) -> Result<Vec<GenericTile>, String> {
        let text = String::from_utf8(input.to_vec()).map_err(|e| e.to_string())?;
        let val: serde_json::Value = serde_json::from_str(&text).map_err(|e| e.to_string())?;

        match val {
            serde_json::Value::Array(arr) => {
                let mut tiles = Vec::new();
                for (i, item) in arr.iter().enumerate() {
                    let payload = serde_json::to_vec(item).unwrap_or_default();
                    let mut meta = HashMap::new();
                    meta.insert("array_index".into(), format!("{}", i));
                    tiles.push(Self::make_tile(&InputFormat::Json, i as u64, &payload, meta));
                }
                if tiles.is_empty() {
                    tiles.push(Self::make_tile(&InputFormat::Json, 0, input, HashMap::new()));
                }
                Ok(tiles)
            }
            serde_json::Value::Object(_) => {
                Ok(vec![Self::make_tile(&InputFormat::Json, 0, input, {
                    let mut m = HashMap::new();
                    m.insert("json_type".into(), "object".into());
                    m
                })])
            }
            _ => Ok(vec![Self::make_tile(&InputFormat::Json, 0, input, HashMap::new())]),
        }
    }

    fn decompose_srt(input: &[u8]) -> Result<Vec<GenericTile>, String> {
        let text = String::from_utf8(input.to_vec()).map_err(|e| e.to_string())?;
        let mut tiles = Vec::new();
        let mut index: u64 = 0;
        let mut current_block: Vec<&str> = Vec::new();

        for line in text.lines() {
            if line.trim().is_empty() && !current_block.is_empty() {
                let block_text: String = current_block.join("\n");
                let mut meta = HashMap::new();
                // Try to extract timestamp
                for l in &current_block {
                    if l.contains("-->") {
                        meta.insert("timestamp".into(), l.trim().to_string());
                        break;
                    }
                }
                tiles.push(Self::make_tile(&InputFormat::Srt, index, block_text.as_bytes(), meta));
                index += 1;
                current_block.clear();
            } else {
                current_block.push(line);
            }
        }
        if !current_block.is_empty() {
            let block_text: String = current_block.join("\n");
            tiles.push(Self::make_tile(&InputFormat::Srt, index, block_text.as_bytes(), HashMap::new()));
        }
        Ok(tiles)
    }

    fn decompose_vtt(input: &[u8]) -> Result<Vec<GenericTile>, String> {
        let text = String::from_utf8(input.to_vec()).map_err(|e| e.to_string())?;
        let mut tiles = Vec::new();
        let mut index: u64 = 0;
        let mut in_header = true;
        let mut current_block: Vec<&str> = Vec::new();

        for line in text.lines() {
            if in_header {
                if line.trim().is_empty() {
                    in_header = false;
                }
                continue;
            }
            if line.trim().is_empty() && !current_block.is_empty() {
                let block_text: String = current_block.join("\n");
                let mut meta = HashMap::new();
                for l in &current_block {
                    if l.contains("-->") {
                        meta.insert("timestamp".into(), l.trim().to_string());
                        break;
                    }
                }
                tiles.push(Self::make_tile(&InputFormat::Vtt, index, block_text.as_bytes(), meta));
                index += 1;
                current_block.clear();
            } else if !line.trim().is_empty() {
                current_block.push(line);
            }
        }
        if !current_block.is_empty() {
            let block_text: String = current_block.join("\n");
            tiles.push(Self::make_tile(&InputFormat::Vtt, index, block_text.as_bytes(), HashMap::new()));
        }
        Ok(tiles)
    }

    fn decompose_whole(format: &InputFormat, input: &[u8]) -> Result<Vec<GenericTile>, String> {
        Ok(vec![GenericTile {
            id: Uuid::new_v4(),
            format: format.clone(),
            index: 0,
            payload: input.to_vec(),
            text_content: String::from_utf8(input.to_vec()).ok(),
            meta: HashMap::new(),
        }])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_detect_json_object() {
        let input = br#"{"name": "test", "value": 42}"#;
        assert_eq!(FormatDetector::detect(input), InputFormat::Json);
    }

    #[test]
    fn test_detect_json_array() {
        let input = br#"[1, 2, 3]"#;
        assert_eq!(FormatDetector::detect(input), InputFormat::Json);
    }

    #[test]
    fn test_detect_csv() {
        let input = b"name,age,city\nAlice,30,NYC\nBob,25,LA";
        assert_eq!(FormatDetector::detect(input), InputFormat::Csv);
    }

    #[test]
    fn test_detect_tsv() {
        let input = b"name\tage\tcity\nAlice\t30\tNYC\nBob\t25\tLA";
        assert_eq!(FormatDetector::detect(input), InputFormat::Tsv);
    }

    #[test]
    fn test_detect_srt() {
        let input = b"1\n00:00:01,000 --> 00:00:04,000\nHello world\n\n2\n00:00:05,000 --> 00:00:08,000\nSecond subtitle";
        assert_eq!(FormatDetector::detect(input), InputFormat::Srt);
    }

    #[test]
    fn test_detect_vtt() {
        let input = b"WEBVTT\n\n00:00:01.000 --> 00:00:04.000\nHello world";
        assert_eq!(FormatDetector::detect(input), InputFormat::Vtt);
    }

    #[test]
    fn test_detect_xml() {
        let input = b"<?xml version=\"1.0\"?><root><item>test</item></root>";
        assert_eq!(FormatDetector::detect(input), InputFormat::Xml);
    }

    #[test]
    fn test_detect_html() {
        let input = b"<!DOCTYPE html><html><body>Hello</body></html>";
        assert_eq!(FormatDetector::detect(input), InputFormat::Html);
    }

    #[test]
    fn test_detect_png() {
        let mut input = vec![0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A];
        input.extend_from_slice(&[0; 100]);
        assert_eq!(FormatDetector::detect(&input), InputFormat::PngImage);
    }

    #[test]
    fn test_detect_jpeg() {
        let mut input = vec![0xFF, 0xD8, 0xFF, 0xE0];
        input.extend_from_slice(&[0; 100]);
        assert_eq!(FormatDetector::detect(&input), InputFormat::JpegImage);
    }

    #[test]
    fn test_detect_wav() {
        let mut input = b"RIFF".to_vec();
        input.extend_from_slice(&[0; 100]);
        assert_eq!(FormatDetector::detect(&input), InputFormat::WavAudio);
    }

    #[test]
    fn test_detect_markdown() {
        let input = b"# Title\n\n## Section\n\nSome paragraph text";
        assert_eq!(FormatDetector::detect(input), InputFormat::Markdown);
    }

    #[test]
    fn test_detect_python() {
        let input = b"import os\n\ndef main():\n    print('hello')\n\nclass Foo:\n    pass";
        assert_eq!(FormatDetector::detect(input), InputFormat::PythonCode);
    }

    #[test]
    fn test_detect_rust() {
        let input = b"use std::io;\n\nfn main() {\n    let x = 42;\n}\n\nimpl Foo {\n    pub fn bar() {}\n}";
        assert_eq!(FormatDetector::detect(input), InputFormat::RustCode);
    }

    #[test]
    fn test_detect_binary() {
        let input: Vec<u8> = (0..256).map(|i| (i % 8) as u8).collect();
        assert_eq!(FormatDetector::detect(&input), InputFormat::Binary);
    }

    #[test]
    fn test_confidence_json() {
        let input = br#"{"key": "value"}"#;
        let c = FormatDetector::confidence(input, &InputFormat::Json);
        assert!(c > 0.9);
        let c_wrong = FormatDetector::confidence(input, &InputFormat::Csv);
        assert_eq!(c_wrong, 0.0);
    }

    #[test]
    fn test_filename_hint() {
        let input = b"some text";
        assert_eq!(
            FormatDetector::detect_with_hint(input, Some("data.csv"), None),
            InputFormat::Csv
        );
    }

    #[test]
    fn test_mime_hint() {
        let input = b"some text";
        assert_eq!(
            FormatDetector::detect_with_hint(input, None, Some("application/json")),
            InputFormat::Json
        );
    }

    #[test]
    fn test_auto_decompose_text() {
        let input = b"line one\nline two\nline three";
        let tiles = AutoDecomposer::decompose(input).unwrap();
        assert_eq!(tiles.len(), 3);
        assert_eq!(tiles[0].format, InputFormat::Text);
        assert_eq!(tiles[0].text_content.as_deref(), Some("line one"));
    }

    #[test]
    fn test_auto_decompose_csv() {
        let input = b"name,age\nAlice,30\nBob,25";
        let tiles = AutoDecomposer::decompose(input).unwrap();
        assert_eq!(tiles.len(), 3);
        assert_eq!(tiles[0].meta.get("row_type").unwrap(), "header");
    }

    #[test]
    fn test_auto_decompose_json_array() {
        let input = br#"[{"a":1},{"a":2},{"a":3}]"#;
        let tiles = AutoDecomposer::decompose(input).unwrap();
        assert_eq!(tiles.len(), 3);
        assert_eq!(tiles[0].format, InputFormat::Json);
    }

    #[test]
    fn test_auto_decompose_srt() {
        let input = b"1\n00:00:01,000 --> 00:00:04,000\nHello\n\n2\n00:00:05,000 --> 00:00:08,000\nWorld";
        let tiles = AutoDecomposer::decompose(input).unwrap();
        assert_eq!(tiles.len(), 2);
        assert!(tiles[0].meta.contains_key("timestamp"));
    }

    #[test]
    fn test_empty_input() {
        assert_eq!(FormatDetector::detect(b""), InputFormat::Unknown);
    }

    #[test]
    fn test_confidence_binary_format() {
        let mut input = vec![0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A];
        input.extend_from_slice(&[0; 100]);
        let c = FormatDetector::confidence(&input, &InputFormat::PngImage);
        assert!(c > 0.95);
    }

    #[test]
    fn test_plain_text_fallback() {
        let input = b"Just some random text without special patterns.";
        assert_eq!(FormatDetector::detect(input), InputFormat::Text);
    }
}
