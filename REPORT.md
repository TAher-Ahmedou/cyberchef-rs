# Technical Report - cyberchef-rs

## 1. Architecture

The project is organized as a Rust binary with a modular structure:

    src/
      main.rs          - CLI entry point using clap
      ops/
        encoding.rs    - Base64, Hex, URL, Binary
        hashing.rs     - MD5, SHA1, SHA256, SHA512
        crypto.rs      - ROT13, Caesar, XOR
        extraction.rs  - IPs, URLs, Emails (regex)
        analysis.rs    - Stats, Entropy, Reverse, CountChar

## 2. Implemented Features (23 operations)

- Encoding: Base64, Hex, URL, Binary (encode + decode)
- Hashing: MD5, SHA1, SHA256, SHA512
- Cipher: ROT13, Caesar cipher, XOR
- Extraction: IP addresses, URLs, Emails using regex
- Analysis: text statistics, entropy, reverse, character count

## 3. Design Choices

- clap v4 with derive macros for clean CLI subcommands
- Each operation is a pure function (no global state)
- Errors are returned as Result<String, String> for simplicity
- Modules are separated by category for easy extension

## 4. Dependencies

| Crate       | Purpose              |
|-------------|----------------------|
| clap        | CLI argument parsing |
| base64      | Base64 encoding      |
| hex         | Hex encoding         |
| urlencoding | URL encoding         |
| md5         | MD5 hashing          |
| sha1        | SHA1 hashing         |
| sha2        | SHA256/SHA512        |
| regex       | Pattern extraction   |

## 5. Testing Strategy

- 20 unit tests embedded in each module (mod tests)
- Tests cover encode/decode roundtrips and known hash values
- cargo clippy passes with no warnings
- Integration test file is present (can be extended)

## 6. Limitations

- No file input support (only CLI arguments)
- No operation chaining
- XOR may produce non-printable output
- Docker could not be tested (not available in dev environment)
