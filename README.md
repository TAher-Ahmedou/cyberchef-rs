# cyberchef-rs

A simple command-line data transformation tool written in Rust, inspired by CyberChef.

## Installation

    git clone <repo-cyberchef-rs>
    cd cyberchef-rs
    cargo build --release

## Usage

    ./target/release/cyberchef <COMMAND> <INPUT>

## Operations (23 total)

| Command         | Description       | Example                                  |
|-----------------|-------------------|------------------------------------------|
| b64-encode      | Base64 encode     | cyberchef b64-encode "hello"           |
| b64-decode      | Base64 decode     | cyberchef b64-decode "aGVsbG8="        |
| hex-encode      | Hex encode        | cyberchef hex-encode "hello"           |
| hex-decode      | Hex decode        | cyberchef hex-decode "68656c6c6f"      |
| url-encode      | URL encode        | cyberchef url-encode "hello world"     |
| url-decode      | URL decode        | cyberchef url-decode "hello%20world"   |
| bin-encode      | Binary encode     | cyberchef bin-encode "A"               |
| bin-decode      | Binary decode     | cyberchef bin-decode "01000001"        |
| md5             | MD5 hash          | cyberchef md5 "hello"                  |
| sha1            | SHA1 hash         | cyberchef sha1 "hello"                 |
| sha256          | SHA256 hash       | cyberchef sha256 "hello"               |
| sha512          | SHA512 hash       | cyberchef sha512 "hello"               |
| rot13           | ROT13 cipher      | cyberchef rot13 "Hello"                |
| caesar-encrypt  | Caesar encrypt    | cyberchef caesar-encrypt "abc" 3       |
| caesar-decrypt  | Caesar decrypt    | cyberchef caesar-decrypt "def" 3       |
| xor             | XOR cipher        | cyberchef xor "hello" 42               |
| extract-ips     | Extract IPs       | cyberchef extract-ips "192.168.1.1"    |
| extract-urls    | Extract URLs      | cyberchef extract-urls "https://x.com" |
| extract-emails  | Extract emails    | cyberchef extract-emails "a@b.com"     |
| stats           | Text statistics   | cyberchef stats "hello world"          |
| entropy         | Entropy score     | cyberchef entropy "hello"              |
| reverse         | Reverse text      | cyberchef reverse "hello"              |
| count-char      | Count a character | cyberchef count-char "hello" l         |

## Docker

    docker build -t cyberchef-rs .
    docker run --rm cyberchef-rs b64-encode "hello"
    docker run --rm cyberchef-rs sha256 "hello"

## Tests

    cargo test
    cargo clippy

## Limitations

- Input is passed as command-line argument only
- XOR output may contain non-printable characters
- No chaining of operations supported
- Docker was not available in the dev environment but Dockerfile is valid
