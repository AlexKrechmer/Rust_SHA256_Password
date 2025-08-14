
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::process;
use std::time::Instant;
use clap::Parser;
use sha2::{Sha256, Digest};
use sha1::Sha1;
use md5;

/// Simple multi-algorithm password cracker
#[derive(Parser, Debug)]
#[command(author, version, about)]
struct Args {
    /// Target hash to crack
    hash: String,
    /// Path to wordlist
    wordlist: String,
    /// Hash algorithm: sha256, sha1, md5
    #[arg(short, long, default_value = "sha256")]
    algo: String,
    /// Silent mode (only output on success)
    #[arg(short, long)]
    silent: bool,
}

fn main() {
    let args = Args::parse();

    let password_file = match File::open(&args.wordlist) {
        Ok(f) => f,
        Err(_) => {
            eprintln!("Error: Cannot open wordlist '{}'", args.wordlist);
            process::exit(1);
        }
    };

    let reader = BufReader::new(password_file);
    let mut attempts = 0;
    let start = Instant::now();

    if !args.silent {
        println!("Cracking hash: {}\nUsing wordlist: {}\nAlgorithm: {}\n",
                 args.hash, args.wordlist, args.algo);
    }

    for line in reader.lines() {
        let password = match line {
            Ok(p) => p.trim().to_string(),
            Err(_) => continue,
        };
        attempts += 1;

        let password_hash = match args.algo.to_lowercase().as_str() {
            "sha256" => {
                let mut hasher = Sha256::new();
                hasher.update(password.as_bytes());
                format!("{:x}", hasher.finalize())
            },
            "sha1" => {
                let mut hasher = Sha1::new();
                hasher.update(password.as_bytes());
                format!("{:x}", hasher.finalize())
            },
            "md5" => {
                let digest = md5::compute(password.as_bytes());
                format!("{:x}", digest)
            },
            _ => {
                eprintln!("Unsupported algorithm '{}'", args.algo);
                process::exit(1);
            }
        };

        if password_hash == args.hash {
            let elapsed = start.elapsed();
            println!("\n? Password found: '{}' after {} attempts in {:.2?}",
                     password, attempts, elapsed);
            process::exit(0);
        }

        if !args.silent {
            println!("[{}] {} -> {}", attempts, password, password_hash);
        }
    }

    let elapsed = start.elapsed();
    println!("\n? Password not found after {} attempts in {:.2?}", attempts, elapsed);
}
