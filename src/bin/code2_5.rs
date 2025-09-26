fn main() {
    let place1 = "hello";
    let place2 ="hello".to_string();
    let other = place1;
    println!("{:?}",other);
    let other = place2;
    //Place2的所有权被转移
    // println!("{:?}",place2);
}