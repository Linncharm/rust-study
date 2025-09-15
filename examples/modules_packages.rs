// Rust 模块和包管理学习示例
// 展示Rust中模块系统的使用

// 使用外部包
use serde_json;
use tokio;

// 使用本地库
use rust_study::{greet, process_with_config, add, subtract, format_name};
use rust_study::config::{Config, ConfigBuilder};

#[tokio::main]
async fn main() {
    println!("=== Rust 模块和包管理学习 ===");
    
    // 1. 使用库函数
    library_usage();
    
    // 2. 配置管理
    config_management();
    
    // 3. 异步编程
    async_programming().await;
    
    // 4. JSON 处理
    json_processing();
    
    // 5. 错误处理
    error_handling();
}

// 1. 使用库函数
fn library_usage() {
    println!("\n--- 使用库函数 ---");
    
    // 使用重新导出的函数
    println!("{}", greet("Rust 学习者"));
    
    // 使用数学函数
    let sum = add(10, 20);
    let diff = subtract(30, 15);
    println!("10 + 20 = {}", sum);
    println!("30 - 15 = {}", diff);
    
    // 使用工具函数
    let full_name = format_name("张", "三");
    println!("全名: {}", full_name);
}

// 2. 配置管理
fn config_management() {
    println!("\n--- 配置管理 ---");
    
    // 使用默认配置
    let default_config = Config::default();
    println!("默认配置: {:?}", default_config);
    
    // 使用配置构建器
    let custom_config = ConfigBuilder::new()
        .app_name("我的Rust应用".to_string())
        .version("2.0.0".to_string())
        .debug(true)
        .port(3000)
        .database_host("localhost".to_string())
        .database_port(5432)
        .database_username("myuser".to_string())
        .database_password("mypassword".to_string())
        .database_name("mydb".to_string())
        .log_level("debug".to_string())
        .build();
    
    println!("自定义配置: {:?}", custom_config);
    
    // 验证配置
    match custom_config.validate() {
        Ok(()) => println!("配置验证通过"),
        Err(e) => println!("配置验证失败: {}", e),
    }
    
    // 获取数据库连接字符串
    println!("数据库URL: {}", custom_config.get_database_url());
    
    // 获取日志配置摘要
    println!("日志配置: {}", custom_config.get_logging_summary());
    
    // 使用配置
    let result = process_with_config(&custom_config);
    println!("处理结果: {}", result);
}

// 3. 异步编程
async fn async_programming() {
    println!("\n--- 异步编程 ---");
    
    // 异步函数
    async fn fetch_data() -> String {
        // 模拟异步操作
        tokio::time::sleep(tokio::time::Duration::from_millis(100)).await;
        "异步数据".to_string()
    }
    
    async fn process_data(data: String) -> String {
        tokio::time::sleep(tokio::time::Duration::from_millis(50)).await;
        format!("处理后的: {}", data)
    }
    
    // 使用 async/await
    let data = fetch_data().await;
    println!("获取的数据: {}", data);
    
    let processed = process_data(data).await;
    println!("处理后的数据: {}", processed);
    
    // 并发执行多个异步任务
    let task1 = fetch_data();
    let task2 = fetch_data();
    
    let (result1, result2) = tokio::join!(task1, task2);
    println!("并发结果1: {}", result1);
    println!("并发结果2: {}", result2);
    
    // 使用 tokio::spawn 创建任务
    let handle = tokio::spawn(async {
        tokio::time::sleep(tokio::time::Duration::from_millis(200)).await;
        "后台任务完成".to_string()
    });
    
    let result = handle.await.unwrap();
    println!("后台任务结果: {}", result);
}

// 4. JSON 处理
fn json_processing() {
    println!("\n--- JSON 处理 ---");
    
    // 定义结构体
    #[derive(serde::Serialize, serde::Deserialize, Debug)]
    struct Person {
        name: String,
        age: u32,
        email: String,
        hobbies: Vec<String>,
    }
    
    // 创建数据
    let person = Person {
        name: "张三".to_string(),
        age: 25,
        email: "zhangsan@example.com".to_string(),
        hobbies: vec!["编程".to_string(), "阅读".to_string(), "运动".to_string()],
    };
    
    // 序列化为JSON
    match serde_json::to_string_pretty(&person) {
        Ok(json) => {
            println!("序列化的JSON:");
            println!("{}", json);
            
            // 反序列化
            match serde_json::from_str::<Person>(&json) {
                Ok(deserialized_person) => {
                    println!("反序列化成功: {:?}", deserialized_person);
                }
                Err(e) => {
                    println!("反序列化失败: {}", e);
                }
            }
        }
        Err(e) => {
            println!("序列化失败: {}", e);
        }
    }
    
    // 处理JSON数组
    let people = vec![
        Person {
            name: "李四".to_string(),
            age: 30,
            email: "lisi@example.com".to_string(),
            hobbies: vec!["音乐".to_string(), "旅行".to_string()],
        },
        Person {
            name: "王五".to_string(),
            age: 28,
            email: "wangwu@example.com".to_string(),
            hobbies: vec!["摄影".to_string(), "美食".to_string()],
        },
    ];
    
    match serde_json::to_string_pretty(&people) {
        Ok(json) => {
            println!("\n人员列表JSON:");
            println!("{}", json);
        }
        Err(e) => {
            println!("序列化人员列表失败: {}", e);
        }
    }
}

// 5. 错误处理
fn error_handling() {
    println!("\n--- 错误处理 ---");
    
    // 使用 Result 类型
    fn divide(a: i32, b: i32) -> Result<i32, String> {
        if b == 0 {
            Err("除数不能为零".to_string())
        } else {
            Ok(a / b)
        }
    }
    
    // 处理错误
    match divide(10, 2) {
        Ok(result) => println!("10 / 2 = {}", result),
        Err(e) => println!("错误: {}", e),
    }
    
    match divide(10, 0) {
        Ok(result) => println!("10 / 0 = {}", result),
        Err(e) => println!("错误: {}", e),
    }
    
    // 使用 ? 操作符
    fn calculate() -> Result<i32, String> {
        let a = divide(20, 4)?;
        let b = divide(30, 6)?;
        Ok(a + b)
    }
    
    match calculate() {
        Ok(result) => println!("计算结果: {}", result),
        Err(e) => println!("计算错误: {}", e),
    }
    
    // 使用 unwrap_or 提供默认值
    let result = divide(10, 0).unwrap_or(0);
    println!("使用默认值: {}", result);
    
    // 使用 unwrap_or_else 进行自定义处理
    let result = divide(10, 0).unwrap_or_else(|e| {
        println!("处理错误: {}", e);
        -1
    });
    println!("自定义处理结果: {}", result);
}

// 辅助函数：创建示例配置文件
fn create_sample_config() -> Result<(), Box<dyn std::error::Error>> {
    let config = ConfigBuilder::new()
        .app_name("示例应用".to_string())
        .version("1.0.0".to_string())
        .debug(true)
        .port(8080)
        .build();
    
    // 保存为TOML格式
    config.save_to_file("config.toml")?;
    println!("配置文件已保存为 config.toml");
    
    // 保存为JSON格式
    config.save_to_json_file("config.json")?;
    println!("配置文件已保存为 config.json");
    
    Ok(())
}

// 在程序开始时创建示例文件
fn _init() {
    if let Err(e) = create_sample_config() {
        eprintln!("创建示例配置文件失败: {}", e);
    }
}
