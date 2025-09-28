fn main() {
    let number = 42;
    match number{
        0 => println!("zero"),
        1 | 2 => println!("one or two"),
        3..=5 => println!("three to five"),
        _ => println!("something else"),
    }
}