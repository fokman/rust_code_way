pub fn temp() -> i32 {
    return 1;
}
fn main() {
    let x = &temp();

    /*
    temp() 是一个值表达式，因为它只是“返回一个值”，没有“内存位置”可以写入。
    */
    // temp() = *x;
}
