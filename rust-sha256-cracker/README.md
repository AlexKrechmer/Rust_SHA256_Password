# Rust Password Cracker

A beginner-friendly **Rust CLI project** demonstrating multi-algorithm password cracking and Rust fundamentals. Originally a simple SHA256 hash cracker framework, this project was expanded into a fully-featured tool capable of cracking large wordlists, including the infamous `rockyou.txt`, with support for multiple hash algorithms.

---

## Features

- Supports **SHA256, SHA1, and MD5** hashes.
- Can use **any text-based wordlist**, including `rockyou.txt`.
- **Verbose mode** prints each attempt; **silent mode** outputs only the result.
- **Timing information** to measure performance.
- Lightweight, beginner-friendly, and fully written in Rust.
- Demonstrates **Rust concepts**: CLI parsing (`clap`), file I/O, loops, and hash computation.

---

## Getting Started

### Prerequisites

- Rust 1.89+  
- Cargo package manager  

### Installation

Clone the repo:

```bash
git clone https://github.com/<your-username>/rust-sha256-cracker.git
cd rust-sha256-cracker
Make sure you have a wordlist, e.g., rockyou.txt:

gzip -d /usr/share/wordlists/rockyou.txt.gz
Usage
cargo run -- <hash> <wordlist> [--algo sha256|sha1|md5] [--silent]
Example with SHA256:

cargo run -- 5e884898da28047151d0e56f8dc6292773603d0d6aabbdd62a11ef721d1542d8 rockyou.txt
Output

Cracking hash: 5e884898da28047151d0e56f8dc6292773603d0d6aabbdd62a11ef721d1542d8
Using wordlist: rockyou.txt
Algorithm: sha256

[1] 123456 -> 8d969eef6...
[2] password -> 5e884898...
✅ Password found: 'password' after 4 attempts in 0.0002s
How This Project Evolved
This project started as a small SHA256 framework, designed to take a hash and a tiny wordlist. Through iterative improvements and hands-on experimentation:

Added multi-algorithm support (SHA1, MD5).

Added RockYou compatibility to demonstrate real-world password cracking scenarios.

Implemented verbose and silent modes, attempt counting, and performance timing.

Turned into a portfolio-ready Rust project, showing beginner-to-intermediate Rust skills and CLI tool design.

Security Disclaimer
This project is for educational purposes only.
Do not use this tool to crack passwords without permission. Respect privacy and follow all laws.

Tech Stack
Rust

sha2 crate for SHA256

sha1 crate for SHA1

md5 crate for MD5

clap crate for CLI parsing

License
MIT License


---

This README frames your project as **hands-on, evolving, and portfolio-friendly**, while making it clear you understand ethical boundaries.  
