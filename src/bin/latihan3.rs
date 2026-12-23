fn luas_persegi_panjang(panjang: u32, lebar: u32) -> u32 {
    panjang * lebar
}

fn main() {
    let panjang: u32 = 10;
    let lebar: u32 = 5;
    let luas: u32 = luas_persegi_panjang(panjang, lebar);
    println!("Luas persegi panjang: {}", luas);
}