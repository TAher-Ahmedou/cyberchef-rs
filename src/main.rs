mod ops;

use clap::{Parser, Subcommand};
use ops::{encoding, hashing, crypto, extraction, analysis};

#[derive(Parser)]
#[command(name = "cyberchef")]
#[command(about = "A simple CLI data transformation tool")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Base64 encode
    B64Encode { input: String },
    /// Base64 decode
    B64Decode { input: String },
    /// Hex encode
    HexEncode { input: String },
    /// Hex decode
    HexDecode { input: String },
    /// URL encode
    UrlEncode { input: String },
    /// URL decode
    UrlDecode { input: String },
    /// Binary encode
    BinEncode { input: String },
    /// Binary decode
    BinDecode { input: String },
    /// MD5 hash
    Md5 { input: String },
    /// SHA1 hash
    Sha1 { input: String },
    /// SHA256 hash
    Sha256 { input: String },
    /// SHA512 hash
    Sha512 { input: String },
    /// ROT13
    Rot13 { input: String },
    /// Caesar encrypt
    CaesarEncrypt { input: String, shift: u8 },
    /// Caesar decrypt
    CaesarDecrypt { input: String, shift: u8 },
    /// XOR cipher
    Xor { input: String, key: u8 },
    /// Extract IPs
    ExtractIps { input: String },
    /// Extract URLs
    ExtractUrls { input: String },
    /// Extract emails
    ExtractEmails { input: String },
    /// Text statistics
    Stats { input: String },
    /// Entropy estimation
    Entropy { input: String },
    /// Reverse text
    Reverse { input: String },
    /// Count a character
    CountChar { input: String, char: char },
}

fn main() {
    let cli = Cli::parse();

    match cli.command {
        Commands::B64Encode { input } => println!("{}", encoding::base64_encode(&input)),
        Commands::B64Decode { input } => match encoding::base64_decode(&input) {
            Ok(r) => println!("{}", r),
            Err(e) => eprintln!("Error: {}", e),
        },
        Commands::HexEncode { input } => println!("{}", encoding::hex_encode(&input)),
        Commands::HexDecode { input } => match encoding::hex_decode(&input) {
            Ok(r) => println!("{}", r),
            Err(e) => eprintln!("Error: {}", e),
        },
        Commands::UrlEncode { input } => println!("{}", encoding::url_encode(&input)),
        Commands::UrlDecode { input } => match encoding::url_decode(&input) {
            Ok(r) => println!("{}", r),
            Err(e) => eprintln!("Error: {}", e),
        },
        Commands::BinEncode { input } => println!("{}", encoding::binary_encode(&input)),
        Commands::BinDecode { input } => match encoding::binary_decode(&input) {
            Ok(r) => println!("{}", r),
            Err(e) => eprintln!("Error: {}", e),
        },
        Commands::Md5 { input } => println!("{}", hashing::md5_hash(&input)),
        Commands::Sha1 { input } => println!("{}", hashing::sha1_hash(&input)),
        Commands::Sha256 { input } => println!("{}", hashing::sha256_hash(&input)),
        Commands::Sha512 { input } => println!("{}", hashing::sha512_hash(&input)),
        Commands::Rot13 { input } => println!("{}", crypto::rot13(&input)),
        Commands::CaesarEncrypt { input, shift } => println!("{}", crypto::caesar_encrypt(&input, shift)),
        Commands::CaesarDecrypt { input, shift } => println!("{}", crypto::caesar_decrypt(&input, shift)),
        Commands::Xor { input, key } => println!("{}", crypto::xor_cipher(&input, key)),
        Commands::ExtractIps { input } => {
            let results = extraction::extract_ips(&input);
            if results.is_empty() { println!("No IPs found."); }
            else { results.iter().for_each(|r| println!("{}", r)); }
        },
        Commands::ExtractUrls { input } => {
            let results = extraction::extract_urls(&input);
            if results.is_empty() { println!("No URLs found."); }
            else { results.iter().for_each(|r| println!("{}", r)); }
        },
        Commands::ExtractEmails { input } => {
            let results = extraction::extract_emails(&input);
            if results.is_empty() { println!("No emails found."); }
            else { results.iter().for_each(|r| println!("{}", r)); }
        },
        Commands::Stats { input } => println!("{}", analysis::text_stats(&input)),
        Commands::Entropy { input } => println!("{:.4}", analysis::entropy(&input)),
        Commands::Reverse { input } => println!("{}", analysis::reverse_text(&input)),
        Commands::CountChar { input, char } => println!("{}", analysis::count_char(&input, char)),
    }
}
