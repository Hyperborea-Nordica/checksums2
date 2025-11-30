use clap::Parser;
use std::fs::File;
use std::io::{self, Read, BufReader};
use std::path::Path;

#[derive(Parser)]
#[command(name = "rust-checksum")]
#[command(version = "0.4.1")]
#[command(about = "Calculate checksums and hashes for files", long_about = None)]
struct Cli {
    /// Hash algorithm to use
    #[arg(short = 'a', long = "algo", default_value = "crc32")]
    algorithm: String,

    /// List available algorithms
    #[arg(short, long)]
    list: bool,

    /// Files to process (reads from stdin if not provided)
    files: Vec<String>,
}

enum HashAlgorithm {
    // Контрольные суммы
    Crc32,

    // Устаревшие криптографические
    Md5,
    Sha1,
}

impl HashAlgorithm {
    fn from_str(s: &str) -> Result<Self, String> {
        match s.to_lowercase().as_str() {
            // Контрольные суммы
            "crc32" => Ok(HashAlgorithm::Crc32),

            // Устаревшие криптографические
            "md5" => Ok(HashAlgorithm::Md5),
            "sha1" => Ok(HashAlgorithm::Sha1),

            _ => Err(format!("Unknown algorithm: {}", s)),
        }
    }

    fn compute_streaming<R: Read>(&self, reader: R) -> io::Result<String> {
        // Потоковое вычисление хэша без загрузки всего файла в память!
        const BUFFER_SIZE: usize = 65536; // 64KB буфер
        let mut buf_reader = BufReader::with_capacity(BUFFER_SIZE, reader);
        let mut buffer = [0u8; BUFFER_SIZE];

        match self {
            HashAlgorithm::Crc32 => {
                let mut hasher = crc32fast::Hasher::new();
                loop {
                    let bytes_read = buf_reader.read(&mut buffer)?;
                    if bytes_read == 0 { break; }
                    hasher.update(&buffer[..bytes_read]);
                }
                Ok(format!("{:08x}", hasher.finalize()))
            }
            HashAlgorithm::Md5 => {
                use md5::Digest;
                let mut hasher = md5::Md5::new();
                loop {
                    let bytes_read = buf_reader.read(&mut buffer)?;
                    if bytes_read == 0 { break; }
                    hasher.update(&buffer[..bytes_read]);
                }
                Ok(hex::encode(hasher.finalize()))
            }
            HashAlgorithm::Sha1 => {
                use sha1::Digest;
                let mut hasher = sha1::Sha1::new();
                loop {
                    let bytes_read = buf_reader.read(&mut buffer)?;
                    if bytes_read == 0 { break; }
                    hasher.update(&buffer[..bytes_read]);
                }
                Ok(hex::encode(hasher.finalize()))
            }
        }
    }
}

fn list_algorithms() {
    println!("Available algorithms:");
    println!("\nChecksums:");
    println!("  crc32        CRC32");
    println!("\nLegacy cryptographic:");
    println!("  md5          MD5");
    println!("  sha1         SHA-1");
}

fn process_reader<R: Read>(reader: R, name: &str, algo: &HashAlgorithm) -> io::Result<()> {
    let hash = algo.compute_streaming(reader)?;
    println!("{}  {}", hash, name);
    Ok(())
}

fn process_file(path: &Path, algo: &HashAlgorithm) -> io::Result<()> {
    let file = File::open(path)?;
    let filename = path.to_string_lossy();
    process_reader(file, &filename, algo)
}

fn main() {
    let cli = Cli::parse();

    if cli.list {
        list_algorithms();
        return;
    }

    let algo = match HashAlgorithm::from_str(&cli.algorithm) {
        Ok(a) => a,
        Err(e) => {
            eprintln!("Error: {}", e);
            eprintln!("Use --list to see available algorithms");
            std::process::exit(1);
        }
    };

    // If no files specified, read from stdin
    if cli.files.is_empty() {
        if let Err(e) = process_reader(io::stdin(), "-", &algo) {
            eprintln!("Error reading stdin: {}", e);
            std::process::exit(1);
        }
        return;
    }

    // Process each file
    let mut has_error = false;
    for filename in &cli.files {
        let path = Path::new(filename);
        if let Err(e) = process_file(path, &algo) {
            eprintln!("Error processing '{}': {}", filename, e);
            has_error = true;
        }
    }

    if has_error {
        std::process::exit(1);
    }
}
