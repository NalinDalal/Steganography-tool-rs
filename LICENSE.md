MIT License

Copyright (c) 2025 Nalin Dalal

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is furnished
to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.

---

### Notes on the code

- The GUI (`eframe`) provides two collapsed panels (client & server). The **client** picks a cover PNG, encrypts the message (via `crypto::encrypt_payload`), creates a payload `nonce + ciphertext`, embeds it via `steg::embed_data_in_png`, writes PNG bytes and sends them to the server over TCP prefixed by a 4-byte big-endian length.

- The **server** listens on the address, accepts length-prefixed PNG bytes, decodes the PNG, extracts payload with `steg::extract_data_from_png`, then uses the first 24 bytes as XChaCha20 nonce and the rest as ciphertext and tries to decrypt it with the supplied password. Decryption success is displayed in the GUI.

- The `crypto::encrypt_payload` returns `(ciphertext, nonce)` where `nonce` is 24 bytes (XChaCha20). The client stores nonce first, then ciphertext. The server expects the same layout.

- The LSB algorithm implemented uses one bit in each of R, G, B channels (3 bits per pixel). The first 4 bytes of hidden payload are a u32 BE length of the embedded byte array, which the extractor uses to know how many bytes follow.

- For simplicity the server stopping logic is not implemented. Stopping a blocking listener gracefully in a simple example would require signaling (e.g., with an AtomicBool and non-blocking listener, or using `tokio` and cancellation). If you want graceful stopping, I can add it.

- The example uses `rfd` for the file open dialog inside the GUI. That works cross-platform.

- I used blocking `TcpListener` for simplicity. If you prefer async with `tokio`, we can convert `run_server_listen` to an async task inside a tokio runtime and use channels to update the GUI state.

- You may need to adjust dependency versions to match your toolchain.
