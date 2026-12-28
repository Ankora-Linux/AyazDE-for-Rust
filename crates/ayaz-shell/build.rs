use std::env;
use std::fs;
use std::path::Path;

const ASSETS: [(&str, &str); 8] = [
    ("assets/bin/wallpaper-arduvaz.jpg.b64", "wallpaper-arduvaz.jpg"),
    (
        "assets/bin/wallpaper-arduvaz-acik.jpg.b64",
        "wallpaper-arduvaz-acik.jpg",
    ),
    ("assets/bin/wallpaper-bakir.jpg.b64", "wallpaper-bakir.jpg"),
    ("assets/bin/wallpaper-bostan.jpg.b64", "wallpaper-bostan.jpg"),
    ("assets/bin/wallpaper-civata.jpg.b64", "wallpaper-civata.jpg"),
    ("assets/bin/wallpaper-kobalt.jpg.b64", "wallpaper-kobalt.jpg"),
    ("assets/bin/logo.png.b64", "logo.png"),
    ("assets/bin/ankora-store.png.b64", "ankora-store.png"),
];

fn b64_val(b: u8) -> Option<u8> {
    match b {
        b'A'..=b'Z' => Some(b - b'A'),
        b'a'..=b'z' => Some(b - b'a' + 26),
        b'0'..=b'9' => Some(b - b'0' + 52),
        b'+' => Some(62),
        b'/' => Some(63),
        _ => None,
    }
}

fn decode_base64(input: &str) -> Vec<u8> {
    let mut out = Vec::with_capacity(input.len() * 3 / 4);
    let mut buf = 0u32;
    let mut bits = 0u8;

    for b in input.bytes() {
        if b == b'=' || b.is_ascii_whitespace() {
            continue;
        }
        let val = b64_val(b).expect("gecersiz base64 karakteri");
        buf = (buf << 6) | u32::from(val);
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push((buf >> bits) as u8);
        }
    }
    out
}

fn main() {
    let out_dir = env::var("OUT_DIR").expect("OUT_DIR tanimli degil");
    let out_path = Path::new(&out_dir);

    for (src, dst) in ASSETS {
        println!("cargo:rerun-if-changed={src}");
        let encoded = fs::read_to_string(src)
            .unwrap_or_else(|e| panic!("Varlik okunamadi ({src}): {e}"));
        let decoded = decode_base64(&encoded);
        let target = out_path.join(dst);
        fs::write(&target, decoded)
            .unwrap_or_else(|e| panic!("Varlik yazilamadi ({}): {e}", target.display()));
    }
}
