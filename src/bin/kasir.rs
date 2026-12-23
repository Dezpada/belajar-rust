const PAJAK_PERSEN: u64 = 11; // 11% pajak

fn hitung_subtotal(harga: u64, jumlah: u64) -> u64 {
    harga * jumlah
}
fn hitung_diskon_persen(subtotal: u64) -> u64 {
    if subtotal >= 100000 {
        10
    } else if subtotal >= 50000 {
        5
    } else {
        0
    }
}
fn hitung_persen(subtotal: u64, persen: u64) -> u64 {
    (subtotal * persen + 50) / 100
}
fn hitung_total(subtotal: u64, pajak: u64) -> u64 {
    subtotal + pajak
}

fn main() {
    println!(" ===== STRUK BELANJA =====");
    let barang = [("Kopi", 18000, 2), ("Roti", 12500, 3), ("Teh", 8000, 1)];
    let mut subtotal = 0;
    for (nama, harga, jumlah) in barang {
        let subtotal_barang = hitung_subtotal(harga, jumlah);
        println!("{} x {} = Rp.{}", nama, jumlah, subtotal_barang);
        subtotal += subtotal_barang;
    }
    let diskon_persen = hitung_diskon_persen(subtotal);
    let hasil_diskon = hitung_persen(subtotal, diskon_persen);
    let total_setelah_diskon = subtotal - hasil_diskon;
    let hasil_pajak: u64 = hitung_persen(total_setelah_diskon, PAJAK_PERSEN);
    let total: u64 = hitung_total(total_setelah_diskon, hasil_pajak);
    println!("----------------------------");
    println!("Subtotal: Rp.{}", subtotal);
    println!("Diskon ({}%) : Rp.{}", diskon_persen, hasil_diskon);
    println!("Setelah diskon: Rp.{}", total_setelah_diskon);
    println!("Pajak ({}%) : Rp.{}", PAJAK_PERSEN, hasil_pajak);
    println!("Total belanja: Rp.{}", total);
    println!("============================");
}