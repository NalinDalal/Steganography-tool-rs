use anyhow::{anyhow, Result};
use image::DynamicImage;
/// Embed bytes into an image using LSB on RGBA channels (skipping alpha for capacity if you prefer).
/// The function will encode the length prefix (u32 big-endian) then the bytes.
/// Returns a DynamicImage (PNG-capable) which you can then write to PNG.
pub fn embed_data_in_png(mut img: DynamicImage, data: &[u8]) -> Result<DynamicImage> {
    // convert to RGBA8
    let mut rgba = img.to_rgba8();
    let (w, h) = rgba.dimensions();
    let capacity_bits = (w as usize) * (h as usize) * 3; // using R,G,B 1 bit each
    let payload_len = 4 + data.len(); // 4 bytes length + data
    let needed_bits = payload_len * 8;
    if needed_bits > capacity_bits {
        return Err(anyhow!(
            "Cover image capacity insufficient: need {} bits, have {} bits",
            needed_bits,
            capacity_bits
        ));
    }

    // serialize length prefix (u32 BE) + data
    let mut payload = Vec::with_capacity(payload_len);
    payload.extend_from_slice(&(data.len() as u32).to_be_bytes());
    payload.extend_from_slice(data);

    let mut bit_iter = payload.iter().flat_map(|byte| {
        (0..8).rev().map(move |b| {
            ((byte >> b) & 1) != 0
        })
    });

    for pixel in rgba.pixels_mut() {
        // use R, G, B channels, leave alpha unchanged
        for i in 0..3 {
            if let Some(bit) = bit_iter.next() {
                let channel = &mut pixel.0[i];
                // set LSB to bit
                if bit {
                    *channel |= 1;
                } else {
                    *channel &= !1;
                }
            } else {
                // no more bits
                return Ok(DynamicImage::ImageRgba8(rgba));
            }
        }
    }

    Ok(DynamicImage::ImageRgba8(rgba))
}

/// Extract data previously embedded by embed_data_in_png
pub fn extract_data_from_png(img: &DynamicImage) -> Result<Vec<u8>> {
    let rgba = img.to_rgba8();
    let mut bits: Vec<u8> = Vec::with_capacity((rgba.width() * rgba.height() * 3) as usize);

    for pixel in rgba.pixels() {
        for i in 0..3 {
            let b = pixel.0[i] & 1;
            bits.push(b);
        }
    }

    // helper: read n bits into a byte
    let mut idx = 0usize;
    let mut read_byte = || -> Option<u8> {
        if idx + 8 > bits.len() {
            return None;
        }
        let mut val = 0u8;
        for _ in 0..8 {
            val = (val << 1) | bits[idx];
            idx += 1;
        }
        Some(val)
    };

    // first 4 bytes: length
    let mut len_bytes = [0u8; 4];
    for i in 0..4 {
        if let Some(b) = read_byte() {
            len_bytes[i] = b;
        } else {
            return Err(anyhow!("Image too small to contain length prefix"));
        }
    }
    let payload_len = u32::from_be_bytes(len_bytes) as usize;

    let mut payload = vec![0u8; payload_len];
    for i in 0..payload_len {
        if let Some(b) = read_byte() {
            payload[i] = b;
        } else {
            return Err(anyhow!("Image claims payload of {} bytes but not enough bits", payload_len));
        }
    }

    Ok(payload)
}

