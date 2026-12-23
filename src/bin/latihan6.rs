fn main() {
    let mut i = 0;
    let x = loop {
        i += 2;
        if i > 7 { break i * 10; }
    };
    println!("{}", x);
}