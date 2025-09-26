fn main() {
    let a = [1, 2, 3];
    let b = &a;
    println!("{:p}", b);
    let mut c = vec![1, 2, 3];
    let d = &mut c;
    d.push(4);
    println!("{:?}", d);
    let e = &42; // => let temp = 42; let e = &temp;
    assert_eq!(*e, 42);
}