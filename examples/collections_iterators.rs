// Rust 集合和迭代器学习示例
// 展示Rust中常用的集合类型和迭代器的使用

use std::collections::HashMap;
use std::collections::HashSet;
use std::collections::BTreeMap;

fn main() {
    println!("=== Rust 集合和迭代器学习 ===");
    
    // 1. 向量 (Vec)
    vector_examples();
    
    // 2. 字符串
    string_examples();
    
    // 3. 哈希映射 (HashMap)
    hashmap_examples();
    
    // 4. 哈希集合 (HashSet)
    hashset_examples();
    
    // 5. 迭代器基础
    iterator_basics();
    
    // 6. 迭代器适配器
    iterator_adapters();
    
    // 7. 迭代器消费者
    iterator_consumers();
    
    // 8. 自定义迭代器
    custom_iterators();
}

// 1. 向量 (Vec)
fn vector_examples() {
    println!("\n--- 向量 (Vec) ---");
    
    // 创建向量
    let mut v: Vec<i32> = Vec::new();
    v.push(5);
    v.push(6);
    v.push(7);
    v.push(8);
    println!("向量: {:?}", v);
    
    // 使用 vec! 宏创建向量
    let v2 = vec![1, 2, 3, 4, 5];
    println!("向量2: {:?}", v2);
    
    // 访问向量元素
    let third: &i32 = &v2[2];
    println!("第三个元素: {}", third);
    
    // 安全访问（返回 Option）
    match v2.get(2) {
        Some(third) => println!("第三个元素: {}", third),
        None => println!("没有第三个元素"),
    }
    
    // 遍历向量
    for i in &v2 {
        println!("元素: {}", i);
    }
    
    // 可变遍历
    let mut v3 = vec![100, 32, 57];
    for i in &mut v3 {
        *i += 50;
    }
    println!("修改后的向量: {:?}", v3);
    
    // 使用枚举存储不同类型
    enum SpreadsheetCell {
        Int(i32),
        Float(f64),
        Text(String),
    }
    
    let row = vec![
        SpreadsheetCell::Int(3),
        SpreadsheetCell::Text(String::from("blue")),
        SpreadsheetCell::Float(10.12),
    ];
    
    for cell in &row {
        match cell {
            SpreadsheetCell::Int(i) => println!("整数: {}", i),
            SpreadsheetCell::Float(f) => println!("浮点数: {}", f),
            SpreadsheetCell::Text(s) => println!("文本: {}", s),
        }
    }
}

// 2. 字符串
fn string_examples() {
    println!("\n--- 字符串 ---");
    
    // 创建字符串
    let mut s = String::new();
    s.push_str("hello");
    s.push(' ');
    s.push_str("world");
    println!("字符串: {}", s);
    
    // 使用 from 创建字符串
    let s2 = String::from("你好，世界！");
    println!("字符串2: {}", s2);
    
    // 字符串拼接
    let s1 = String::from("Hello, ");
    let s2 = String::from("world!");
    let s3 = s1 + &s2;  // s1 被移动
    println!("拼接结果: {}", s3);
    
    // 使用 format! 宏
    let s1 = String::from("tic");
    let s2 = String::from("tac");
    let s3 = String::from("toe");
    let s = format!("{}-{}-{}", s1, s2, s3);
    println!("format! 结果: {}", s);
    println!("s1 仍然可用: {}", s1);
    
    // 字符串长度（字节数）
    let len = String::from("Hola").len();
    println!("'Hola' 的长度: {}", len);
    
    // 中文字符串长度
    let len = String::from("你好").len();
    println!("'你好' 的字节长度: {}", len);
    
    // 字符串切片
    let hello = "Здравствуйте";
    let s = &hello[0..4];
    println!("字符串切片: {}", s);
    
    // 遍历字符串
    for c in "नमस्ते".chars() {
        println!("字符: {}", c);
    }
    
    for b in "नमस्ते".bytes() {
        println!("字节: {}", b);
    }
}

// 3. 哈希映射 (HashMap)
fn hashmap_examples() {
    println!("\n--- 哈希映射 (HashMap) ---");
    
    // 创建哈希映射
    let mut scores = HashMap::new();
    scores.insert(String::from("Blue"), 10);
    scores.insert(String::from("Yellow"), 50);
    println!("分数: {:?}", scores);
    
    // 访问值
    let team_name = String::from("Blue");
    let score = scores.get(&team_name);
    match score {
        Some(s) => println!("{} 队的分数: {}", team_name, s),
        None => println!("没有找到 {} 队的分数", team_name),
    }
    
    // 遍历哈希映射
    for (key, value) in &scores {
        println!("{}: {}", key, value);
    }
    
    // 只在键没有对应值时插入
    scores.entry(String::from("Yellow")).or_insert(50);
    scores.entry(String::from("Blue")).or_insert(50);
    scores.entry(String::from("Red")).or_insert(50);
    println!("更新后的分数: {:?}", scores);
    
    // 根据旧值更新值
    let text = "hello world wonderful world";
    let mut map = HashMap::new();
    
    for word in text.split_whitespace() {
        let count = map.entry(word).or_insert(0);
        *count += 1;
    }
    println!("单词计数: {:?}", map);
    
    // 使用 collect 创建哈希映射
    let teams = vec![String::from("Blue"), String::from("Yellow")];
    let initial_scores = vec![10, 50];
    let scores: HashMap<_, _> = teams.iter().zip(initial_scores.iter()).collect();
    println!("从向量创建的哈希映射: {:?}", scores);
}

// 4. 哈希集合 (HashSet)
fn hashset_examples() {
    println!("\n--- 哈希集合 (HashSet) ---");
    
    // 创建哈希集合
    let mut books = HashSet::new();
    books.insert("A Tale of Two Cities".to_string());
    books.insert("The Odyssey".to_string());
    books.insert("The Great Gatsby".to_string());
    println!("书籍集合: {:?}", books);
    
    // 检查元素是否存在
    if books.contains("The Odyssey") {
        println!("集合中包含《奥德赛》");
    }
    
    // 插入元素
    books.insert("1984".to_string());
    println!("添加《1984》后: {:?}", books);
    
    // 移除元素
    books.remove("The Great Gatsby");
    println!("移除《了不起的盖茨比》后: {:?}", books);
    
    // 集合操作
    let set1: HashSet<i32> = [1, 2, 3, 4, 5].iter().cloned().collect();
    let set2: HashSet<i32> = [4, 5, 6, 7, 8].iter().cloned().collect();
    
    // 并集
    let union: HashSet<_> = set1.union(&set2).collect();
    println!("并集: {:?}", union);
    
    // 交集
    let intersection: HashSet<_> = set1.intersection(&set2).collect();
    println!("交集: {:?}", intersection);
    
    // 差集
    let difference: HashSet<_> = set1.difference(&set2).collect();
    println!("差集: {:?}", difference);
}

// 5. 迭代器基础
fn iterator_basics() {
    println!("\n--- 迭代器基础 ---");
    
    // 创建迭代器
    let v1 = vec![1, 2, 3];
    let v1_iter = v1.iter();
    
    // 使用 for 循环遍历
    for val in v1_iter {
        println!("值: {}", val);
    }
    
    // 迭代器是惰性的
    let v1 = vec![1, 2, 3];
    let v1_iter = v1.iter();
    let v2: Vec<_> = v1_iter.collect();  // 消费迭代器
    println!("收集的向量: {:?}", v2);
    
    // 迭代器方法
    let v1 = vec![1, 2, 3];
    let v1_iter = v1.iter();
    let total: i32 = v1_iter.sum();
    println!("总和: {}", total);
    
    // 可变迭代器
    let mut v1 = vec![1, 2, 3];
    let v1_iter = v1.iter_mut();
    for val in v1_iter {
        *val += 1;
    }
    println!("修改后的向量: {:?}", v1);
    
    // 获取所有权的迭代器
    let v1 = vec![1, 2, 3];
    let v1_iter = v1.into_iter();
    for val in v1_iter {
        println!("值: {}", val);
    }
    // v1 不再可用，因为所有权被移动了
}

// 6. 迭代器适配器
fn iterator_adapters() {
    println!("\n--- 迭代器适配器 ---");
    
    let v1 = vec![1, 2, 3, 4, 5];
    
    // map 适配器
    let v2: Vec<_> = v1.iter().map(|x| x * 2).collect();
    println!("map 结果: {:?}", v2);
    
    // filter 适配器
    let v3: Vec<_> = v1.iter().filter(|x| **x % 2 == 0).collect();
    println!("filter 结果: {:?}", v3);
    
    // map 和 filter 链式调用
    let v4: Vec<_> = v1.iter()
        .map(|x| x * 2)
        .filter(|x| *x % 4 == 0)
        .collect();
    println!("链式调用结果: {:?}", v4);
    
    // enumerate 适配器
    let v5: Vec<_> = v1.iter().enumerate().collect();
    println!("enumerate 结果: {:?}", v5);
    
    // zip 适配器
    let v6 = vec![1, 2, 3];
    let v7 = vec![4, 5, 6];
    let v8: Vec<_> = v6.iter().zip(v7.iter()).collect();
    println!("zip 结果: {:?}", v8);
    
    // take 适配器
    let v9: Vec<_> = v1.iter().take(3).collect();
    println!("take 结果: {:?}", v9);
    
    // skip 适配器
    let v10: Vec<_> = v1.iter().skip(2).collect();
    println!("skip 结果: {:?}", v10);
    
    // rev 适配器
    let v11: Vec<_> = v1.iter().rev().collect();
    println!("rev 结果: {:?}", v11);
}

// 7. 迭代器消费者
fn iterator_consumers() {
    println!("\n--- 迭代器消费者 ---");
    
    let v1 = vec![1, 2, 3, 4, 5];
    
    // sum 消费者
    let sum: i32 = v1.iter().sum();
    println!("总和: {}", sum);
    
    // count 消费者
    let count = v1.iter().count();
    println!("元素数量: {}", count);
    
    // max 和 min 消费者
    let max = v1.iter().max();
    let min = v1.iter().min();
    println!("最大值: {:?}, 最小值: {:?}", max, min);
    
    // any 和 all 消费者
    let has_even = v1.iter().any(|x| *x % 2 == 0);
    let all_positive = v1.iter().all(|x| *x > 0);
    println!("有偶数: {}, 都为正数: {}", has_even, all_positive);
    
    // find 消费者
    let first_even = v1.iter().find(|x| *x % 2 == 0);
    println!("第一个偶数: {:?}", first_even);
    
    // position 消费者
    let pos = v1.iter().position(|x| *x == 3);
    println!("3 的位置: {:?}", pos);
    
    // fold 消费者
    let sum = v1.iter().fold(0, |acc, x| acc + x);
    println!("fold 求和: {}", sum);
    
    // reduce 消费者
    let max = v1.iter().reduce(|acc, x| if x > acc { x } else { acc });
    println!("reduce 最大值: {:?}", max);
}

// 8. 自定义迭代器
fn custom_iterators() {
    println!("\n--- 自定义迭代器 ---");
    
    // 实现 Iterator trait
    struct Counter {
        count: u32,
    }
    
    impl Counter {
        fn new() -> Counter {
            Counter { count: 0 }
        }
    }
    
    impl Iterator for Counter {
        type Item = u32;
        
        fn next(&mut self) -> Option<Self::Item> {
            if self.count < 5 {
                self.count += 1;
                Some(self.count)
            } else {
                None
            }
        }
    }
    
    // 使用自定义迭代器
    let mut counter = Counter::new();
    for i in counter {
        println!("计数器: {}", i);
    }
    
    // 使用迭代器适配器
    let sum: u32 = Counter::new()
        .zip(Counter::new().skip(1))
        .map(|(a, b)| a * b)
        .filter(|x| x % 3 == 0)
        .sum();
    println!("自定义迭代器计算: {}", sum);
    
    // 实现 IntoIterator trait
    struct MyCollection {
        data: Vec<i32>,
    }
    
    impl MyCollection {
        fn new() -> MyCollection {
            MyCollection { data: vec![1, 2, 3, 4, 5] }
        }
    }
    
    impl IntoIterator for MyCollection {
        type Item = i32;
        type IntoIter = std::vec::IntoIter<Self::Item>;
        
        fn into_iter(self) -> Self::IntoIter {
            self.data.into_iter()
        }
    }
    
    // 使用 IntoIterator
    let collection = MyCollection::new();
    for item in collection {
        println!("集合元素: {}", item);
    }
    
    // 实现 FromIterator trait
    #[derive(Debug)]
    struct MyVec<T> {
        data: Vec<T>,
    }
    
    impl<T> MyVec<T> {
        fn new() -> MyVec<T> {
            MyVec { data: Vec::new() }
        }
    }
    
    impl<T> FromIterator<T> for MyVec<T> {
        fn from_iter<I: IntoIterator<Item = T>>(iter: I) -> Self {
            let mut my_vec = MyVec::new();
            for item in iter {
                my_vec.data.push(item);
            }
            my_vec
        }
    }
    
    // 使用 FromIterator
    let my_vec: MyVec<i32> = (1..6).collect();
    println!("自定义集合: {:?}", my_vec);
}
