fn fizzbuzz(n: u32) {
    if n % 3 == 0 && n % 5 == 0 {
        println!("FizzBuzz");
    } else if n % 3 == 0 {
        println!("Fizz");
    } else if n % 5 == 0 {
        println!("Buzz");
    } else {
        println!("Hitung : {}", n);
    }
}

fn function_while() {
    println!("");
    println!("Looping dengan while");
    let mut hitung = 1;
    while hitung <= 20 {
        fizzbuzz(hitung);
        hitung += 1;
    }
}

fn function_for() {
    println!("");
    println!("Looping dengan for");
    for hitung in 1..=20 {
        fizzbuzz(hitung);
    }
}
fn function_loop() {
    println!("");
    println!("Looping dengan loop");
    let mut hitung = 1;
    loop {
        fizzbuzz(hitung);
        hitung += 1;
        if hitung > 20 {
            break;
        }
    }
}
fn main() {
    function_while();
    function_for();
    function_loop();
}