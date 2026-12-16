fn jaga_hutan(pohon: u32) -> u32 {
    let pesan = "hutan tetap berdiri";
    println!("{pesan}: {pohon} pohon");
    pohon + 1
}

fn main() {
    let jumlah = jaga_hutan(42);
    assert!(jumlah > 42);
}
