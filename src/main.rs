use std::sync::{Arc, Mutex};
use std::thread;
use eframe::egui;
use rfd::FileDialog;

mod crypto;
mod steg;

use crypto::{decrypt_payload, encrypt_payload};
use steg::{embed_data_in_png, extract_data_from_png};

struct AppState {
    cover_path: String,
    password: String,
    message: String,
    server_addr: String,
    client_status: String,
    listen_addr: String,
    server_password: String,
    server_status: String,
    last_received: String,
    running_server: bool,
}

impl Default for AppState {
    fn default() -> Self {
        Self {
            cover_path: "".to_owned(),
            password: "".to_owned(),
            message: "".to_owned(),
            server_addr: "127.0.0.1:9000".to_owned(),
            client_status: "".to_owned(),
            listen_addr: "0.0.0.0:9000".to_owned(),
            server_password: "".to_owned(),
            server_status: "".to_owned(),
            last_received: "".to_owned(),
            running_server: false,
        }
    }
}

#[derive(Clone)]
struct SharedState(Arc<Mutex<AppState>>);

impl eframe::App for SharedState {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let mut s = self.0.lock().unwrap();

        egui::CentralPanel::default().show(ctx, |ui| {
            ui.heading("Steggg — GUI (Steganography + XChaCha20-Poly1305 + TCP)");
            ui.separator();

            ui.horizontal(|ui| {
                ui.collapsing("Client (Embed & Send)", |ui| {
                    ui.horizontal(|ui| {
                        if ui.button("Pick Cover PNG").clicked() {
                            if let Some(path) = FileDialog::new().add_filter("png", &["png"]).pick_file() {
                                s.cover_path = path.display().to_string();
                            }
                        }
                        ui.label(&s.cover_path);
                    });

                    ui.label("Password:");
                    ui.text_edit_singleline(&mut s.password);

                    ui.label("Message to hide:");
                    ui.add(egui::TextEdit::multiline(&mut s.message).desired_rows(6));

                    ui.horizontal(|ui| {
                        ui.label("Server address:");
                        ui.text_edit_singleline(&mut s.server_addr);
                    });

                    if ui.button("Embed & Send").clicked() {
                        let cover = s.cover_path.clone();
                        let password = s.password.clone();
                        let message = s.message.clone();
                        let server_addr = s.server_addr.clone();
                        s.client_status = "Embedding & sending...".to_string();

                        thread::spawn(move || {
                            match run_client_send(&cover, &password, message.as_bytes(), &server_addr) {
                                Ok(_) => log::info!("Sent OK"),
                                Err(e) => log::error!("Client send error: {:?}", e),
                            }
                        });
                    }

                    ui.label(format!("Status: {}", s.client_status));
                });

                ui.separator();

                ui.collapsing("Server (Listen & Receive)", |ui| {
                    ui.horizontal(|ui| {
                        ui.label("Listen address:");
                        ui.text_edit_singleline(&mut s.listen_addr);
                    });

                    ui.label("Password:");
                    ui.text_edit_singleline(&mut s.server_password);

                    if !s.running_server {
                        if ui.button("Start Listening").clicked() {
                            let addr = s.listen_addr.clone();
                            let password = s.server_password.clone();
                            s.server_status = format!("Starting listener on {}", addr);
                            s.running_server = true;

                            let shared_for_thread = self.clone();
                            thread::spawn(move || {
                                if let Err(e) = run_server_listen(&addr, &password, &shared_for_thread) {
                                    log::error!("Server error: {:?}", e);
                                    let mut st = shared_for_thread.0.lock().unwrap();
                                    st.server_status = format!("Server error: {:?}", e);
                                    st.running_server = false;
                                }
                            });
                        }
                    } else {
                        if ui.button("Stop Listening").clicked() {
                            let mut st = self.0.lock().unwrap();
                            st.server_status = "Stopping not implemented. Restart app to stop.".to_owned();
                        }
                    }

                    ui.label(format!("Server status: {}", s.server_status));
                    ui.separator();
                    ui.label("Last received message:");
                    ui.add(egui::TextEdit::multiline(&mut s.last_received).desired_rows(8));
                });
            });

            ui.add_space(10.0);
            ui.label("Notes: The current example spawns a simple TCP server thread. Stopping gracefully isn't implemented here — restart app to stop the server.");
        });
    }
}

fn run_client_send(cover_path: &str, password: &str, message: &[u8], server_addr: &str) -> anyhow::Result<()> {
    use std::fs;
    use std::io::Write;
    use std::net::TcpStream;

    let cover_bytes = fs::read(cover_path)?;
    let img = image::load_from_memory(&cover_bytes)?;
    let (ciphertext, nonce) = encrypt_payload(password.as_bytes(), message)?;

    let mut payload = Vec::new();
    payload.extend_from_slice(&nonce);
    payload.extend_from_slice(&ciphertext);

    let stego_png = embed_data_in_png(img, &payload)?;

    let mut buf: Vec<u8> = Vec::new();
    stego_png.write_to(&mut std::io::Cursor::new(&mut buf), image::ImageOutputFormat::Png)?;

    let mut stream = TcpStream::connect(server_addr)?;
    let len = (buf.len() as u32).to_be_bytes();
    stream.write_all(&len)?;
    stream.write_all(&buf)?;
    stream.flush()?;

    Ok(())
}

fn run_server_listen(listen_addr: &str, password: &str, shared: &SharedState) -> anyhow::Result<()> {
    use std::io::Read;
    use std::net::TcpListener;

    let listener = TcpListener::bind(listen_addr)?;
    {
        let mut st = shared.0.lock().unwrap();
        st.server_status = format!("Listening on {}", listen_addr);
    }

    for stream in listener.incoming() {
        match stream {
            Ok(mut stream) => {
                let mut len_buf = [0u8; 4];
                stream.read_exact(&mut len_buf)?;
                let len = u32::from_be_bytes(len_buf) as usize;

                let mut buf = vec![0u8; len];
                stream.read_exact(&mut buf)?;

                match image::load_from_memory(&buf) {
                    Ok(img) => {
                        match extract_data_from_png(&img) {
                            Ok(payload) => {
                                if payload.len() < 24 {
                                    let mut st = shared.0.lock().unwrap();
                                    st.server_status = "Payload too small".into();
                                    continue;
                                }
                                let (nonce_bytes, ct) = payload.split_at(24);
                                match decrypt_payload(password.as_bytes(), nonce_bytes, ct) {
                                    Ok(plaintext) => {
                                        let mut st = shared.0.lock().unwrap();
                                        st.last_received = String::from_utf8_lossy(&plaintext).to_string();
                                        st.server_status = "Received and decrypted".to_string();
                                    }
                                    Err(e) => {
                                        let mut st = shared.0.lock().unwrap();
                                        st.server_status = format!("Decryption failed: {:?}", e);
                                    }
                                }
                            }
                            Err(e) => {
                                let mut st = shared.0.lock().unwrap();
                                st.server_status = format!("Payload extraction failed: {:?}", e);
                            }
                        }
                    }
                    Err(e) => {
                        let mut st = shared.0.lock().unwrap();
                        st.server_status = format!("Failed to decode image: {:?}", e);
                    }
                }
            }
            Err(e) => {
                let mut st = shared.0.lock().unwrap();
                st.server_status = format!("Accept error: {:?}", e);
            }
        }
    }

    Ok(())
}

fn main() {
    let _ = env_logger::builder().is_test(false).try_init();
    let app = SharedState(Arc::new(Mutex::new(AppState::default())));
    let native_options = eframe::NativeOptions::default();
    eframe::run_native("Steggg GUI", native_options, Box::new(|_cc| Box::new(app))).unwrap();
}
