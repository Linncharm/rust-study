// Rust 结构体和枚举学习示例
// 展示Rust中自定义数据类型的使用

fn main() {
    println!("=== Rust 结构体和枚举学习 ===");
    
    // 1. 结构体基础
    struct_basics();
    
    // 2. 方法语法
    method_syntax();
    
    // 3. 枚举基础
    enum_basics();
    
    // 4. Option 枚举
    option_enum();
    
    // 5. match 控制流
    match_control_flow();
    
    // 6. if let 简洁控制流
    if_let_control_flow();
}

// 1. 结构体基础
fn struct_basics() {
    println!("\n--- 结构体基础 ---");
    
    // 定义结构体
    struct User {
        username: String,
        email: String,
        sign_in_count: u64,
        active: bool,
    }
    
    // 创建结构体实例
    let mut user1 = User {
        email: String::from("someone@example.com"),
        username: String::from("someusername123"),
        active: true,
        sign_in_count: 1,
    };
    
    // 访问字段
    println!("用户名: {}", user1.username);
    println!("邮箱: {}", user1.email);
    
    // 修改可变结构体的字段
    user1.email = String::from("anotheremail@example.com");
    println!("修改后的邮箱: {}", user1.email);
    
    // 使用结构体更新语法
    let user2 = User {
        email: String::from("another@example.com"),
        username: String::from("anotherusername567"),
        ..user1  // 使用 user1 的其余字段
    };
    println!("用户2: {} ({})", user2.username, user2.email);
    
    // 元组结构体
    struct Color(i32, i32, i32);
    struct Point(i32, i32, i32);
    
    let black = Color(0, 0, 0);
    let origin = Point(0, 0, 0);
    
    println!("黑色: RGB({}, {}, {})", black.0, black.1, black.2);
    println!("原点: ({}, {}, {})", origin.0, origin.1, origin.2);
    
    // 类单元结构体
    struct AlwaysEqual;
    let subject = AlwaysEqual;
    println!("类单元结构体创建成功");
    
    // 使用函数构建结构体
    let user3 = build_user(String::from("test@example.com"), String::from("testuser"));
    println!("用户3: {} ({})", user3.username, user3.email);
}

fn build_user(email: String, username: String) -> User {
    User {
        email,      // 字段简写语法
        username,   // 字段简写语法
        active: true,
        sign_in_count: 1,
    }
}

// 2. 方法语法
fn method_syntax() {
    println!("\n--- 方法语法 ---");
    
    // 定义矩形结构体
    struct Rectangle {
        width: u32,
        height: u32,
    }
    
    // 实现方法
    impl Rectangle {
        // 关联函数（类似于静态方法）
        fn square(size: u32) -> Rectangle {
            Rectangle {
                width: size,
                height: size,
            }
        }
        
        // 方法（第一个参数是 self）
        fn area(&self) -> u32 {
            self.width * self.height
        }
        
        // 可变方法
        fn scale(&mut self, factor: u32) {
            self.width *= factor;
            self.height *= factor;
        }
        
        // 获取所有权的方法
        fn into_tuple(self) -> (u32, u32) {
            (self.width, self.height)
        }
        
        // 方法可以接受其他参数
        fn can_hold(&self, other: &Rectangle) -> bool {
            self.width > other.width && self.height > other.height
        }
    }
    
    // 使用关联函数
    let square = Rectangle::square(10);
    println!("正方形面积: {}", square.area());
    
    // 使用方法
    let rect1 = Rectangle {
        width: 30,
        height: 50,
    };
    println!("矩形面积: {}", rect1.area());
    
    let rect2 = Rectangle {
        width: 10,
        height: 40,
    };
    let rect3 = Rectangle {
        width: 60,
        height: 45,
    };
    
    println!("rect1 能容纳 rect2: {}", rect1.can_hold(&rect2));
    println!("rect1 能容纳 rect3: {}", rect1.can_hold(&rect3));
    
    // 可变方法
    let mut rect4 = Rectangle {
        width: 5,
        height: 5,
    };
    println!("缩放前面积: {}", rect4.area());
    rect4.scale(2);
    println!("缩放后面积: {}", rect4.area());
    
    // 获取所有权的方法
    let rect5 = Rectangle {
        width: 3,
        height: 4,
    };
    let (w, h) = rect5.into_tuple();
    println!("矩形尺寸: {}x{}", w, h);
    // rect5 不再可用，因为所有权被移动了
}

// 3. 枚举基础
fn enum_basics() {
    println!("\n--- 枚举基础 ---");
    
    // 定义枚举
    enum IpAddrKind {
        V4,
        V6,
    }
    
    // 使用枚举
    let four = IpAddrKind::V4;
    let six = IpAddrKind::V6;
    
    route(four);
    route(six);
    
    // 枚举可以包含数据
    enum IpAddr {
        V4(String),
        V6(String),
    }
    
    let home = IpAddr::V4(String::from("127.0.0.1"));
    let loopback = IpAddr::V6(String::from("::1"));
    
    // 枚举可以包含不同类型和数量的数据
    enum Message {
        Quit,                           // 没有数据
        Move { x: i32, y: i32 },        // 命名字段
        Write(String),                  // 单个 String
        ChangeColor(i32, i32, i32),     // 三个 i32
    }
    
    // 为枚举实现方法
    impl Message {
        fn call(&self) {
            match self {
                Message::Quit => println!("退出消息"),
                Message::Move { x, y } => println!("移动到 ({}, {})", x, y),
                Message::Write(text) => println!("写入消息: {}", text),
                Message::ChangeColor(r, g, b) => println!("改变颜色到 RGB({}, {}, {})", r, g, b),
            }
        }
    }
    
    let m = Message::Write(String::from("hello"));
    m.call();
    
    let m2 = Message::Move { x: 10, y: 20 };
    m2.call();
}

fn route(ip_kind: IpAddrKind) {
    match ip_kind {
        IpAddrKind::V4 => println!("路由 IPv4"),
        IpAddrKind::V6 => println!("路由 IPv6"),
    }
}

// 4. Option 枚举
fn option_enum() {
    println!("\n--- Option 枚举 ---");
    
    // Option<T> 是 Rust 标准库定义的枚举
    // enum Option<T> {
    //     Some(T),
    //     None,
    // }
    
    let some_number = Some(5);
    let some_string = Some("a string");
    let absent_number: Option<i32> = None;
    
    println!("some_number: {:?}", some_number);
    println!("some_string: {:?}", some_string);
    println!("absent_number: {:?}", absent_number);
    
    // Option 的好处是强制处理空值的情况
    let x: i8 = 5;
    let y: Option<i8> = Some(5);
    
    // let sum = x + y;  // 这行会编译错误，因为不能直接相加
    let sum = x + y.unwrap_or(0);  // 使用 unwrap_or 提供默认值
    println!("x + y = {}", sum);
    
    // 安全地处理 Option
    match some_number {
        Some(value) => println!("值是: {}", value),
        None => println!("没有值"),
    }
    
    match absent_number {
        Some(value) => println!("值是: {}", value),
        None => println!("没有值"),
    }
}

// 5. match 控制流
fn match_control_flow() {
    println!("\n--- match 控制流 ---");
    
    // match 是 Rust 中最强大的控制流运算符
    enum Coin {
        Penny,
        Nickel,
        Dime,
        Quarter,
    }
    
    fn value_in_cents(coin: Coin) -> u8 {
        match coin {
            Coin::Penny => {
                println!("幸运便士!");
                1
            }
            Coin::Nickel => 5,
            Coin::Dime => 10,
            Coin::Quarter => 25,
        }
    }
    
    let coin = Coin::Penny;
    println!("硬币价值: {} 分", value_in_cents(coin));
    
    // match 绑定值
    enum UsState {
        Alabama,
        Alaska,
        // ... 其他州
    }
    
    enum CoinWithState {
        Penny,
        Nickel,
        Dime,
        Quarter(UsState),
    }
    
    fn value_in_cents_with_state(coin: CoinWithState) -> u8 {
        match coin {
            CoinWithState::Penny => 1,
            CoinWithState::Nickel => 5,
            CoinWithState::Dime => 10,
            CoinWithState::Quarter(state) => {
                println!("来自 {:?} 的 25 分硬币!", state);
                25
            }
        }
    }
    
    let coin = CoinWithState::Quarter(UsState::Alaska);
    println!("硬币价值: {} 分", value_in_cents_with_state(coin));
    
    // match 与 Option
    fn plus_one(x: Option<i32>) -> Option<i32> {
        match x {
            None => None,
            Some(i) => Some(i + 1),
        }
    }
    
    let five = Some(5);
    let six = plus_one(five);
    let none = plus_one(None);
    
    println!("plus_one(Some(5)) = {:?}", six);
    println!("plus_one(None) = {:?}", none);
    
    // 通配符和 _ 占位符
    let some_u8_value = 0u8;
    match some_u8_value {
        1 => println!("一"),
        3 => println!("三"),
        5 => println!("五"),
        7 => println!("七"),
        _ => println!("其他值"),  // _ 匹配所有其他值
    }
}

// 6. if let 简洁控制流
fn if_let_control_flow() {
    println!("\n--- if let 简洁控制流 ---");
    
    // if let 是 match 的语法糖，用于只关心一种模式的情况
    let some_u8_value = Some(3u8);
    
    // 使用 match
    match some_u8_value {
        Some(3) => println!("三"),
        _ => (),
    }
    
    // 使用 if let（更简洁）
    if let Some(3) = some_u8_value {
        println!("三");
    }
    
    // if let 可以与 else 一起使用
    let mut count = 0;
    let coin = CoinWithState::Quarter(UsState::Alaska);
    
    if let CoinWithState::Quarter(state) = coin {
        println!("来自 {:?} 的 25 分硬币!", state);
    } else {
        count += 1;
    }
    
    println!("计数: {}", count);
    
    // 使用 if let 重写 while let
    let mut stack = Vec::new();
    stack.push(1);
    stack.push(2);
    stack.push(3);
    
    while let Some(top) = stack.pop() {
        println!("{}", top);
    }
    
    // for 循环中的模式匹配
    let v = vec!['a', 'b', 'c'];
    for (index, value) in v.iter().enumerate() {
        println!("{}: {}", index, value);
    }
    
    // let 语句中的模式匹配
    let (x, y, z) = (1, 2, 3);
    println!("x = {}, y = {}, z = {}", x, y, z);
    
    // 函数参数中的模式匹配
    fn print_coordinates(&(x, y): &(i32, i32)) {
        println!("当前位置: ({}, {})", x, y);
    }
    
    let point = (3, 5);
    print_coordinates(&point);
}
