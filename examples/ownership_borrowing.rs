// Rust 所有权和借用学习示例
// 这是Rust最重要的概念之一

fn main() {
    println!("=== Rust 所有权和借用学习 ===");
    
    // 1. 所有权基础
    ownership_basics();
    
    // 2. 引用和借用
    references_and_borrowing();
    
    // 3. 切片类型
    slice_type();
    
    // 4. 生命周期基础
    lifetime_basics();
}

// 1. 所有权基础
fn ownership_basics() {
    println!("\n--- 所有权基础 ---");
    
    // 所有权规则：
    // 1. Rust 中的每一个值都有一个被称为其 所有者（owner）的变量。
    // 2. 值在任一时刻有且只有一个所有者。
    // 3. 当所有者（变量）离开作用域，这个值将被丢弃。
    
    // 变量作用域
    {
        let s = String::from("hello"); // s 进入作用域
        println!("s = {}", s);
    } // s 离开作用域，内存被释放
    
    // 移动（Move）
    let s1 = String::from("hello");
    let s2 = s1;  // s1 被移动到 s2，s1 不再有效
    // println!("s1 = {}", s1);  // 这行会编译错误
    println!("s2 = {}", s2);
    
    // 克隆（Clone）
    let s3 = String::from("hello");
    let s4 = s3.clone();  // 深拷贝
    println!("s3 = {}, s4 = {}", s3, s4);  // 两者都有效
    
    // 拷贝（Copy）- 适用于栈上的数据
    let x = 5;
    let y = x;  // x 被拷贝到 y
    println!("x = {}, y = {}", x, y);  // 两者都有效
    
    // 函数与所有权
    let s = String::from("hello");
    takes_ownership(s);  // s 被移动到函数中
    // println!("s = {}", s);  // 这行会编译错误
    
    let x = 5;
    makes_copy(x);  // x 被拷贝到函数中
    println!("x = {}", x);  // x 仍然有效
    
    // 返回值与所有权
    let s1 = gives_ownership();
    let s2 = String::from("hello");
    let s3 = takes_and_gives_back(s2);  // s2 被移动
    println!("s1 = {}, s3 = {}", s1, s3);
}

fn takes_ownership(some_string: String) {
    println!("takes_ownership: {}", some_string);
} // some_string 离开作用域，内存被释放

fn makes_copy(some_integer: i32) {
    println!("makes_copy: {}", some_integer);
} // some_integer 离开作用域，但因为是 Copy 类型，没有特殊操作

fn gives_ownership() -> String {
    let some_string = String::from("hello");
    some_string  // 返回 some_string 并移出给调用者
}

fn takes_and_gives_back(a_string: String) -> String {
    a_string  // 返回 a_string 并移出给调用者
}

// 2. 引用和借用
fn references_and_borrowing() {
    println!("\n--- 引用和借用 ---");
    
    // 引用允许你使用值但不获取其所有权
    let s1 = String::from("hello");
    let len = calculate_length(&s1);  // 传递引用
    println!("'{}' 的长度是 {}", s1, len);  // s1 仍然有效
    
    // 可变引用
    let mut s = String::from("hello");
    change(&mut s);
    println!("可变引用修改后: {}", s);
    
    // 引用规则：
    // 1. 在任意给定时间，要么只能有一个可变引用，要么只能有多个不可变引用
    // 2. 引用必须总是有效的
    
    // 多个不可变引用是可以的
    let s = String::from("hello");
    let r1 = &s;
    let r2 = &s;
    println!("r1 = {}, r2 = {}", r1, r2);
    
    // 可变引用和不可变引用不能同时存在
    let mut s = String::from("hello");
    let r1 = &s;      // 不可变引用
    let r2 = &s;      // 不可变引用
    println!("r1 = {}, r2 = {}", r1, r2);
    // r1 和 r2 的作用域在这里结束
    
    let r3 = &mut s;  // 可变引用
    println!("r3 = {}", r3);
    
    // 悬垂引用（Dangling References）
    // let reference_to_nothing = dangle();  // 这行会编译错误
    let valid_reference = no_dangle();
    println!("有效引用: {}", valid_reference);
}

fn calculate_length(s: &String) -> usize {
    s.len()
} // s 离开作用域，但因为它是引用，所以不会释放内存

fn change(some_string: &mut String) {
    some_string.push_str(", world");
}

// fn dangle() -> &String {  // 这行会编译错误
//     let s = String::from("hello");
//     &s  // 返回 s 的引用
// } // s 离开作用域，内存被释放，但返回了引用

fn no_dangle() -> String {
    let s = String::from("hello");
    s  // 返回 s 的所有权
}

// 3. 切片类型
fn slice_type() {
    println!("\n--- 切片类型 ---");
    
    // 字符串切片
    let s = String::from("hello world");
    let hello = &s[0..5];
    let world = &s[6..11];
    println!("hello = '{}', world = '{}'", hello, world);
    
    // 简写形式
    let s = String::from("hello world");
    let hello = &s[..5];
    let world = &s[6..];
    let whole = &s[..];
    println!("hello = '{}', world = '{}', whole = '{}'", hello, world, whole);
    
    // 字符串字面量就是切片
    let s = "Hello, world!";  // s 的类型是 &str
    println!("字符串字面量: {}", s);
    
    // 数组切片
    let a = [1, 2, 3, 4, 5];
    let slice = &a[1..3];
    println!("数组切片: {:?}", slice);
    
    // 使用切片作为参数
    let my_string = String::from("hello world");
    let word = first_word(&my_string[..]);
    println!("第一个单词: '{}'", word);
    
    let my_string_literal = "hello world";
    let word = first_word(&my_string_literal[..]);
    println!("第一个单词: '{}'", word);
    
    // 更简洁的写法
    let word = first_word(&my_string);
    println!("第一个单词: '{}'", word);
    
    let word = first_word(my_string_literal);
    println!("第一个单词: '{}'", word);
}

fn first_word(s: &str) -> &str {
    let bytes = s.as_bytes();
    
    for (i, &item) in bytes.iter().enumerate() {
        if item == b' ' {
            return &s[0..i];
        }
    }
    
    &s[..]
}

// 4. 生命周期基础
fn lifetime_basics() {
    println!("\n--- 生命周期基础 ---");
    
    // 生命周期确保引用有效
    let string1 = String::from("abcd");
    let string2 = "xyz";
    
    let result = longest(string1.as_str(), string2);
    println!("较长的字符串是: {}", result);
    
    // 结构体中的生命周期
    let novel = String::from("Call me Ishmael. Some years ago...");
    let first_sentence = novel.split('.').next().expect("找不到 '.'");
    let i = ImportantExcerpt {
        part: first_sentence,
    };
    println!("重要摘录: {}", i.part);
}

// 生命周期注解
fn longest<'a>(x: &'a str, y: &'a str) -> &'a str {
    if x.len() > y.len() {
        x
    } else {
        y
    }
}

// 结构体中的生命周期
struct ImportantExcerpt<'a> {
    part: &'a str,
}

impl<'a> ImportantExcerpt<'a> {
    fn level(&self) -> i32 {
        3
    }
    
    fn announce_and_return_part(&self, announcement: &str) -> &str {
        println!("注意！{}", announcement);
        self.part
    }
}
