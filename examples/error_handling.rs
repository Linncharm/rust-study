// Rust 错误处理学习示例
// 展示Rust中处理错误的两种主要方式：panic! 和 Result

use std::fs::File;
use std::io::ErrorKind;
use std::io::Read;

fn main() {
    println!("=== Rust 错误处理学习 ===");
    
    // 1. panic! 宏
    panic_examples();
    
    // 2. Result 枚举
    result_examples();
    
    // 3. 传播错误
    error_propagation();
    
    // 4. 自定义错误类型
    custom_error_types();
    
    // 5. 错误处理最佳实践
    error_handling_best_practices();
}

// 1. panic! 宏
fn panic_examples() {
    println!("\n--- panic! 宏 ---");
    
    // panic! 宏用于不可恢复的错误
    // 当程序遇到 panic! 时，它会打印错误信息，展开并清理栈，然后退出
    
    // 直接调用 panic!
    // panic!("程序崩溃了！");
    
    // 通过代码触发 panic
    let v = vec![1, 2, 3];
    // let element = v[99];  // 这行会 panic，因为索引越界
    
    // 使用 expect 方法
    let file = File::open("hello.txt").expect("无法打开文件 hello.txt");
    println!("文件打开成功");
    
    // 使用 unwrap 方法
    let file = File::open("hello.txt").unwrap();
    println!("文件打开成功");
}

// 2. Result 枚举
fn result_examples() {
    println!("\n--- Result 枚举 ---");
    
    // Result<T, E> 是 Rust 标准库定义的枚举
    // enum Result<T, E> {
    //     Ok(T),
    //     Err(E),
    // }
    
    // 使用 match 处理 Result
    let file_result = File::open("hello.txt");
    
    match file_result {
        Ok(file) => println!("文件打开成功: {:?}", file),
        Err(error) => match error.kind() {
            ErrorKind::NotFound => println!("文件未找到"),
            ErrorKind::PermissionDenied => println!("权限被拒绝"),
            other_error => println!("其他错误: {:?}", other_error),
        },
    }
    
    // 使用 unwrap_or_else 处理错误
    let file = File::open("hello.txt").unwrap_or_else(|error| {
        if error.kind() == ErrorKind::NotFound {
            File::create("hello.txt").unwrap_or_else(|error| {
                panic!("创建文件时出错: {:?}", error);
            })
        } else {
            panic!("打开文件时出错: {:?}", error);
        }
    });
    println!("文件处理完成");
    
    // 使用 ? 操作符（在返回 Result 的函数中）
    match read_username_from_file() {
        Ok(username) => println!("用户名: {}", username),
        Err(e) => println!("读取用户名失败: {}", e),
    }
}

// 3. 传播错误
fn error_propagation() {
    println!("\n--- 传播错误 ---");
    
    // 使用 ? 操作符传播错误
    match read_username_from_file_short() {
        Ok(username) => println!("用户名: {}", username),
        Err(e) => println!("读取用户名失败: {}", e),
    }
    
    // 使用 ? 操作符的链式调用
    match read_username_from_file_chain() {
        Ok(username) => println!("用户名: {}", username),
        Err(e) => println!("读取用户名失败: {}", e),
    }
}

fn read_username_from_file() -> Result<String, std::io::Error> {
    let mut f = File::open("hello.txt")?;
    let mut s = String::new();
    f.read_to_string(&mut s)?;
    Ok(s)
}

fn read_username_from_file_short() -> Result<String, std::io::Error> {
    let mut s = String::new();
    File::open("hello.txt")?.read_to_string(&mut s)?;
    Ok(s)
}

fn read_username_from_file_chain() -> Result<String, std::io::Error> {
    std::fs::read_to_string("hello.txt")
}

// 4. 自定义错误类型
fn custom_error_types() {
    println!("\n--- 自定义错误类型 ---");
    
    // 定义自定义错误类型
    #[derive(Debug)]
    enum MyError {
        DivisionByZero,
        NegativeNumber,
        FileNotFound(String),
    }
    
    impl std::fmt::Display for MyError {
        fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
            match self {
                MyError::DivisionByZero => write!(f, "除零错误"),
                MyError::NegativeNumber => write!(f, "负数错误"),
                MyError::FileNotFound(filename) => write!(f, "文件未找到: {}", filename),
            }
        }
    }
    
    impl std::error::Error for MyError {}
    
    // 使用自定义错误类型
    fn divide(a: i32, b: i32) -> Result<i32, MyError> {
        if b == 0 {
            Err(MyError::DivisionByZero)
        } else if a < 0 || b < 0 {
            Err(MyError::NegativeNumber)
        } else {
            Ok(a / b)
        }
    }
    
    // 测试自定义错误
    match divide(10, 2) {
        Ok(result) => println!("10 / 2 = {}", result),
        Err(e) => println!("错误: {}", e),
    }
    
    match divide(10, 0) {
        Ok(result) => println!("10 / 0 = {}", result),
        Err(e) => println!("错误: {}", e),
    }
    
    match divide(-10, 2) {
        Ok(result) => println!("-10 / 2 = {}", result),
        Err(e) => println!("错误: {}", e),
    }
    
    // 使用 anyhow 和 thiserror 进行更高级的错误处理
    // 这些是第三方库，需要在 Cargo.toml 中添加依赖
}

// 5. 错误处理最佳实践
fn error_handling_best_practices() {
    println!("\n--- 错误处理最佳实践 ---");
    
    // 1. 使用 Result 而不是 panic! 来处理可恢复的错误
    fn safe_divide(a: f64, b: f64) -> Result<f64, String> {
        if b == 0.0 {
            Err("除数不能为零".to_string())
        } else {
            Ok(a / b)
        }
    }
    
    // 2. 使用 ? 操作符简化错误传播
    fn process_numbers() -> Result<(), String> {
        let result1 = safe_divide(10.0, 2.0)?;
        let result2 = safe_divide(20.0, 4.0)?;
        println!("结果1: {}, 结果2: {}", result1, result2);
        Ok(())
    }
    
    match process_numbers() {
        Ok(()) => println!("处理完成"),
        Err(e) => println!("处理失败: {}", e),
    }
    
    // 3. 使用 unwrap_or 提供默认值
    let config = std::env::var("CONFIG_PATH")
        .unwrap_or_else(|_| "default_config.toml".to_string());
    println!("配置路径: {}", config);
    
    // 4. 使用 unwrap_or_else 进行自定义错误处理
    let port = std::env::var("PORT")
        .unwrap_or_else(|_| "8080".to_string())
        .parse::<u16>()
        .unwrap_or_else(|_| {
            eprintln!("警告: 无效的端口号，使用默认端口 8080");
            8080
        });
    println!("端口: {}", port);
    
    // 5. 使用 expect 提供有意义的错误信息
    let home = std::env::var("HOME")
        .expect("HOME 环境变量未设置");
    println!("家目录: {}", home);
    
    // 6. 使用 match 进行详细的错误处理
    let result = std::fs::read_to_string("config.toml");
    match result {
        Ok(content) => println!("配置文件内容长度: {}", content.len()),
        Err(error) => {
            match error.kind() {
                std::io::ErrorKind::NotFound => {
                    println!("配置文件未找到，使用默认配置");
                }
                std::io::ErrorKind::PermissionDenied => {
                    println!("没有权限读取配置文件");
                }
                _ => {
                    println!("读取配置文件时出错: {}", error);
                }
            }
        }
    }
    
    // 7. 使用 Result 的 map 和 map_err 方法
    let number = "42".parse::<i32>()
        .map(|n| n * 2)
        .map_err(|e| format!("解析数字失败: {}", e));
    
    match number {
        Ok(n) => println!("解析结果: {}", n),
        Err(e) => println!("错误: {}", e),
    }
    
    // 8. 使用 Result 的 and_then 方法进行链式操作
    let result = "hello"
        .parse::<String>()
        .and_then(|s| Ok(s.to_uppercase()))
        .and_then(|s| Ok(s + " WORLD"));
    
    match result {
        Ok(s) => println!("链式操作结果: {}", s),
        Err(e) => println!("链式操作失败: {}", e),
    }
}

// 辅助函数：创建示例文件
fn create_sample_file() -> std::io::Result<()> {
    std::fs::write("hello.txt", "Hello, World!")?;
    Ok(())
}

// 在程序开始时创建示例文件
fn _init() {
    if let Err(e) = create_sample_file() {
        eprintln!("创建示例文件失败: {}", e);
    }
}
