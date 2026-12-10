use std::io::Write;

fn main() {
    // Windows: icon and version info in the .exe (`velt bundle` passes them through).
    velt_build::windows_resources().compile();

    // Ballast: a few MB of incompressible bytes, so that the installer download takes long
    // enough to see the progress bar in the test. DEMO_BALLAST_MB=0 turns it off.
    println!("cargo:rerun-if-env-changed=DEMO_BALLAST_MB");
    let mb: usize = std::env::var("DEMO_BALLAST_MB").ok().and_then(|v| v.parse().ok()).unwrap_or(40);
    let out = std::path::PathBuf::from(std::env::var("OUT_DIR").unwrap()).join("ballast.bin");
    let mut f = std::io::BufWriter::new(std::fs::File::create(out).unwrap());
    let mut x: u64 = 0x9E37_79B9_7F4A_7C15;
    for _ in 0..(mb << 17) {
        // xorshift64*: looks random to LZMA, so the installer stays large.
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        f.write_all(&x.wrapping_mul(0x2545_F491_4F6C_DD1D).to_le_bytes()).unwrap();
    }
}
