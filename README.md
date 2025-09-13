# Steggg ‒ TCP Steganography Tool

Steggg is a Rust-based steganography tool that lets you hide encrypted messages inside PNG images, then send them over TCP connections. It provides both client and server modes, enabling secure message transmission hidden within images.

## Features

- **LSB Steganography** — embeds data by modifying the least significant bits of image pixels.
- **XChaCha20-Poly1305 Encryption** — payloads are encrypted with an authenticated encryption scheme before embedding.
- **Password-Based Key Derivation** — user supplies a password; SHA-256 is used to derive the encryption key.
- **Client/Server Architecture** — client embeds and sends; server receives, extracts, and decrypts.
- **Flexible Input** — can accept secret messages from a file or from standard input (stdin).
- **PNG Format** — uses PNG images as “cover” images for embedding.

## Requirements

- Rust (version 1.70 or newer)
- A PNG image to use as the cover
- Network connectivity (TCP) between client and server

## Installation

```bash
git clone https://github.com/pixperk/steggg.git
cd steggg
cargo build --release
```

## Usage

### Running the Server

```bash
cargo run -- server <listening_address:port> <password>
```

Example:

```bash
cargo run -- server 0.0.0.0:9000 mysecretpassword
```

### Sending a Message from the Client

From a file:

```bash
cargo run -- client <server_address:port> <cover_image.png> <password> <secret_message_file>
```

Example:

```bash
cargo run -- client 127.0.0.1:9000 cover.png mysecretpassword secret.txt
```

From standard input:

```bash
echo "Hello, hidden world!" | cargo run -- client 127.0.0.1:9000 cover.png mysecretpassword -
```

(The `-` indicates reading the secret message from stdin.)

## How It Works

1. **Client Side**
   - Reads secret message (from file or stdin).
   - Derives encryption key from supplied password (via SHA-256).
   - Encrypts the message using XChaCha20-Poly1305.
   - Embeds the encrypted message into the cover PNG’s pixels using LSB steganography.
   - Sends the stego’d image over TCP to the server.

2. **Server Side**
   - Listens for incoming connections.
   - Receives the stego image.
   - Extracts the embedded encrypted payload.
   - Decrypts using the same password/key derivation.
   - Outputs the original secret message.

## Security & Limitations

- The “hidden” message is protected by encryption, but LSB steganography is not perfect — stego images may be detectable via statistical analysis.
- Use strong, high-entropy passwords to reduce risk.
- There is no integrity-checking of the image cover itself; modifications in transit (outside of the embedding) may corrupt the hidden data.
- Designed more for proof-of-concept or educational uses rather than high-security or adversarial scenarios.

## File Structure

```
src/
├── main.rs       # CLI entry point, argument parsing
├── client.rs     # Client implementation
├── server.rs     # Server implementation
├── crypto.rs     # Encryption / decryption logic
├── steg.rs       # Steganography embedding and extraction code
└── net.rs        # TCP networking utilities

Cargo.toml         # Rust project manifest
.gitignore
```

## Dependencies

- \[`tokio`] — async runtime for networking
- \[`image`] — for reading/writing PNG images
- \[`chacha20poly1305`] — AEAD encryption
- \[`sha2`] — for SHA-256 key derivation
- \[`rand`] — for randomness
- \[`anyhow`]\` / error handling
- \[`byteorder`] — for serializing prefixed length fields etc.

## License

This project is provided for educational purposes. Use responsibly and in accordance with applicable law.
