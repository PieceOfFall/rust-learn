use std::io;

fn main() {
    // 浮点型 （f32 是单精度浮点数，f64 是双精度浮点数。）
    let _x = 2.0; // f64

    let _y: f32 = 3.0; // f32

    // 数值运算
    // addition
    let _sum = 5 + 10;

    // subtraction
    let _difference = 95.5 - 4.3;

    // multiplication
    let _product = 4 * 30;

    // division
    let _quotient = 56.7 / 32.2;
    let _truncated = -5 / 3; // 结果为 -1

    // remainder
    let _remainder = 43 % 5;

    // 布尔类型
    let _t = true;

    let _f: bool = false; // with explicit type annotation

    // 字符类型 ( Unicode 标量值 )
    let _c = 'z';
    let _z: char = 'ℤ'; // with explicit type annotation
    const _HEART_EYED_CAT: char = '😻';

    // 元组类型
    const TUP: (i32, f64, u8) = (500, 6.4, 1);
    let (_x, y, _z) = TUP;
    println!("The value of y is: {y}");

    let x: (i32, f64, u8) = (500, 6.4, 1);
    let _five_hundred = x.0;
    let _six_point_four = x.1;
    let _one = x.2;
    println!("{}", _six_point_four);

    // 数组类型
    let _months = ["January", "February", "March", "April", "May", "June", "July",
        "August", "September", "October", "November", "December"];
    let __a: [i32; 5] = [1, 2, 3, 4, 5];

    let ___a = [3; 5];

    let a = [1, 2, 3, 4, 5];

    let _first = a[0];
    let _second = a[1];

    println!("Please enter an array index.");

    let mut index = String::new();

    io::stdin()
        .read_line(&mut index)
        .expect("Failed to read line");

    let index: usize = index
        .trim()
        .parse()
        .expect("Index entered was not a number");

    let element = a[index];

    println!("The value of the element at index {index} is: {element}");
}
