// Rust 基础语法学习示例
// 这个文件展示了Rust的基本语法特性

fn main() {
    println!("=== Rust 基础语法学习 ===");
    
    // 1. 变量和可变性
    variables_and_mutability();
    
    // 2. 数据类型
    data_types();
    
    // 3. 函数
    functions();
    
    // 4. 控制流
    control_flow();
    
    // 5. 字符串
    string_examples();
}

// 1. 变量和可变性
fn variables_and_mutability() {
    println!("\n--- 变量和可变性 ---");
    
    // 不可变变量（默认）
    let x = 5;
    println!("不可变变量 x = {}", x);
    
    // 可变变量
    let mut y = 5;
    println!("可变变量 y = {}", y);
    y = 6;
    println!("修改后 y = {}", y);
    
    // 变量遮蔽（shadowing）
    let z = 5;
    let z = z + 1;  // 重新声明，类型可以改变
    let z = z * 2;
    println!("变量遮蔽 z = {}", z);
    
    // 常量
    const MAX_POINTS: u32 = 100_000;
    println!("常量 MAX_POINTS = {}", MAX_POINTS);
}

// 2. 数据类型
fn data_types() {
    println!("\n--- 数据类型 ---");
    
    // 整数类型
    let a: i32 = 42;
    let b: u64 = 100;
    println!("整数: i32 = {}, u64 = {}", a, b);
    
    // 浮点数类型
    let c: f64 = 3.14;
    println!("浮点数: f64 = {}", c);
    
    // 布尔类型
    let d: bool = true;
    println!("布尔值: {}", d);
    
    // 字符类型（Unicode）
    let e: char = '中';
    println!("字符: {}", e);
    
    // 元组
    let tup: (i32, f64, u8) = (500, 6.4, 1);
    let (x, y, z) = tup;  // 解构
    println!("元组解构: x={}, y={}, z={}", x, y, z);
    println!("元组访问: tup.0={}", tup.0);
    
    // 数组
    let arr = [1, 2, 3, 4, 5];
    println!("数组: {:?}", arr);
    println!("数组第一个元素: {}", arr[0]);
}

// 3. 函数
fn functions() {
    println!("\n--- 函数 ---");
    
    // 基本函数
    let result = add(5, 3);
    println!("5 + 3 = {}", result);
    
    // 表达式和语句
    let y = {
        let x = 3;
        x + 1  // 表达式，没有分号
    };
    println!("表达式结果: {}", y);
    
    // 返回值的函数
    let five = five();
    println!("five() 返回: {}", five);
    
    // 带参数的函数
    print_labeled_measurement(5, 'h');
}

fn add(a: i32, b: i32) -> i32 {
    a + b  // 最后一个表达式作为返回值
}

fn five() -> i32 {
    5
}

fn print_labeled_measurement(value: i32, unit_label: char) {
    println!("测量值: {}{}", value, unit_label);
}

// 4. 控制流
fn control_flow() {
    println!("\n--- 控制流 ---");
    
    // if 表达式
    let number = 6;
    if number % 4 == 0 {
        println!("number 能被 4 整除");
    } else if number % 3 == 0 {
        println!("number 能被 3 整除");
    } else if number % 2 == 0 {
        println!("number 能被 2 整除");
    } else {
        println!("number 不能被 4、3 或 2 整除");
    }
    
    // 在 let 语句中使用 if
    let condition = true;
    let number = if condition { 5 } else { 6 };
    println!("条件表达式结果: {}", number);
    
    // loop 循环
    let mut counter = 0;
    let result = loop {
        counter += 1;
        if counter == 10 {
            break counter * 2;  // 返回值
        }
    };
    println!("loop 结果: {}", result);
    
    // while 循环
    let mut number = 3;
    while number != 0 {
        println!("{}!", number);
        number -= 1;
    }
    println!("LIFTOFF!!!");
    
    // for 循环
    let a = [10, 20, 30, 40, 50];
    for element in a.iter() {
        println!("数组元素: {}", element);
    }
    
    // 范围循环
    for number in (1..4).rev() {
        println!("{}!", number);
    }
    println!("LIFTOFF!!!");
}

// 5. 字符串
fn string_examples() {
    println!("\n--- 字符串 ---");
    
    // 字符串字面量（&str）
    let s1 = "Hello, 世界!";
    println!("字符串字面量: {}", s1);
    
    // String 类型
    let mut s2 = String::from("Hello");
    s2.push_str(", Rust!");
    println!("String: {}", s2);
    
    // 字符串拼接
    let s3 = String::from("Hello, ");
    let s4 = String::from("World!");
    let s5 = s3 + &s4;  // s3 被移动，不能再使用
    println!("拼接结果: {}", s5);
    
    // 使用 format! 宏
    let s6 = String::from("Hello");
    let s7 = String::from("World");
    let s8 = format!("{} {}", s6, s7);
    println!("format! 结果: {}", s8);
    println!("s6 仍然可用: {}", s6);  // s6 仍然可用
}
