fn main() {
    let out = 42;
    /*fn add(i: i32, j: i32) -> i32 {
        // i + j + out  // 报错！不能访问外部变量
    }*/

    // 闭包可以！
    let closure_annotated = |i: i32, j: i32| -> i32 { i + j + out };
    let closure_inferred = |i, j| i + j + out;  // 类型自动推断

    let i = 1;
    let j = 2;

    // assert_eq!(3, add(i, j));               // 1+2=3
    assert_eq!(45, closure_annotated(i, j)); // 1+2+42=45
    assert_eq!(45, closure_inferred(i, j));  // 同样结果
}