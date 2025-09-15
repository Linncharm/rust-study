// 工具模块
// 提供各种实用工具函数

use std::collections::HashMap;

/// 格式化姓名
pub fn format_name(first: &str, last: &str) -> String {
    format!("{} {}", first, last)
}

/// 反转字符串
pub fn reverse_string(s: &str) -> String {
    s.chars().rev().collect()
}

/// 检查字符串是否为回文
pub fn is_palindrome(s: &str) -> bool {
    let s = s.to_lowercase();
    let s = s.chars().filter(|c| c.is_alphanumeric()).collect::<String>();
    s == reverse_string(&s)
}

/// 计算字符串中字符的频率
pub fn char_frequency(s: &str) -> HashMap<char, usize> {
    let mut freq = HashMap::new();
    for c in s.chars() {
        *freq.entry(c).or_insert(0) += 1;
    }
    freq
}

/// 生成随机字符串
pub fn generate_random_string(length: usize) -> String {
    use std::collections::hash_map::DefaultHasher;
    use std::hash::{Hash, Hasher};
    use std::time::{SystemTime, UNIX_EPOCH};
    
    let mut result = String::new();
    let chars: Vec<char> = "abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789".chars().collect();
    
    for i in 0..length {
        let seed = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos() as u64 + i as u64;
        
        let mut hasher = DefaultHasher::new();
        seed.hash(&mut hasher);
        let hash = hasher.finish();
        
        let index = (hash as usize) % chars.len();
        result.push(chars[index]);
    }
    
    result
}

/// 验证邮箱格式
pub fn is_valid_email(email: &str) -> bool {
    email.contains('@') && email.contains('.') && !email.starts_with('@') && !email.ends_with('@')
}

/// 验证手机号格式（简单版本）
pub fn is_valid_phone(phone: &str) -> bool {
    phone.chars().all(|c| c.is_ascii_digit()) && phone.len() == 11
}

/// 计算两个字符串的编辑距离（Levenshtein距离）
pub fn levenshtein_distance(s1: &str, s2: &str) -> usize {
    let s1_chars: Vec<char> = s1.chars().collect();
    let s2_chars: Vec<char> = s2.chars().collect();
    let s1_len = s1_chars.len();
    let s2_len = s2_chars.len();
    
    if s1_len == 0 {
        return s2_len;
    }
    if s2_len == 0 {
        return s1_len;
    }
    
    let mut matrix = vec![vec![0; s2_len + 1]; s1_len + 1];
    
    for i in 0..=s1_len {
        matrix[i][0] = i;
    }
    for j in 0..=s2_len {
        matrix[0][j] = j;
    }
    
    for i in 1..=s1_len {
        for j in 1..=s2_len {
            let cost = if s1_chars[i - 1] == s2_chars[j - 1] { 0 } else { 1 };
            matrix[i][j] = (matrix[i - 1][j] + 1)
                .min(matrix[i][j - 1] + 1)
                .min(matrix[i - 1][j - 1] + cost);
        }
    }
    
    matrix[s1_len][s2_len]
}

/// 生成斐波那契数列
pub fn fibonacci(n: usize) -> Vec<u64> {
    if n == 0 {
        return vec![];
    }
    if n == 1 {
        return vec![0];
    }
    if n == 2 {
        return vec![0, 1];
    }
    
    let mut fib = vec![0, 1];
    for i in 2..n {
        fib.push(fib[i - 1] + fib[i - 2]);
    }
    fib
}

/// 排序算法：冒泡排序
pub fn bubble_sort<T: PartialOrd>(mut arr: Vec<T>) -> Vec<T> {
    let len = arr.len();
    for i in 0..len {
        for j in 0..len - 1 - i {
            if arr[j] > arr[j + 1] {
                arr.swap(j, j + 1);
            }
        }
    }
    arr
}

/// 排序算法：快速排序
pub fn quick_sort<T: PartialOrd + Clone>(arr: &[T]) -> Vec<T> {
    if arr.len() <= 1 {
        return arr.to_vec();
    }
    
    let pivot = &arr[arr.len() / 2];
    let mut left = Vec::new();
    let mut right = Vec::new();
    let mut equal = Vec::new();
    
    for item in arr {
        if item < pivot {
            left.push(item.clone());
        } else if item > pivot {
            right.push(item.clone());
        } else {
            equal.push(item.clone());
        }
    }
    
    let mut result = quick_sort(&left);
    result.extend(equal);
    result.extend(quick_sort(&right));
    result
}

/// 二分查找
pub fn binary_search<T: PartialOrd>(arr: &[T], target: &T) -> Option<usize> {
    let mut left = 0;
    let mut right = arr.len();
    
    while left < right {
        let mid = left + (right - left) / 2;
        if &arr[mid] == target {
            return Some(mid);
        } else if &arr[mid] < target {
            left = mid + 1;
        } else {
            right = mid;
        }
    }
    
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_format_name() {
        assert_eq!(format_name("张", "三"), "张 三");
    }

    #[test]
    fn test_reverse_string() {
        assert_eq!(reverse_string("hello"), "olleh");
        assert_eq!(reverse_string("世界"), "界世");
    }

    #[test]
    fn test_is_palindrome() {
        assert!(is_palindrome("racecar"));
        assert!(is_palindrome("A man a plan a canal Panama"));
        assert!(!is_palindrome("hello"));
    }

    #[test]
    fn test_char_frequency() {
        let freq = char_frequency("hello");
        assert_eq!(freq.get(&'l'), Some(&2));
        assert_eq!(freq.get(&'h'), Some(&1));
    }

    #[test]
    fn test_is_valid_email() {
        assert!(is_valid_email("test@example.com"));
        assert!(!is_valid_email("invalid-email"));
        assert!(!is_valid_email("@example.com"));
    }

    #[test]
    fn test_is_valid_phone() {
        assert!(is_valid_phone("13800138000"));
        assert!(!is_valid_phone("123"));
        assert!(!is_valid_phone("abc12345678"));
    }

    #[test]
    fn test_levenshtein_distance() {
        assert_eq!(levenshtein_distance("kitten", "sitting"), 3);
        assert_eq!(levenshtein_distance("hello", "hello"), 0);
    }

    #[test]
    fn test_fibonacci() {
        assert_eq!(fibonacci(0), vec![]);
        assert_eq!(fibonacci(1), vec![0]);
        assert_eq!(fibonacci(5), vec![0, 1, 1, 2, 3]);
    }

    #[test]
    fn test_bubble_sort() {
        assert_eq!(bubble_sort(vec![3, 1, 4, 1, 5]), vec![1, 1, 3, 4, 5]);
        assert_eq!(bubble_sort(vec![5, 4, 3, 2, 1]), vec![1, 2, 3, 4, 5]);
    }

    #[test]
    fn test_quick_sort() {
        assert_eq!(quick_sort(&[3, 1, 4, 1, 5]), vec![1, 1, 3, 4, 5]);
        assert_eq!(quick_sort(&[5, 4, 3, 2, 1]), vec![1, 2, 3, 4, 5]);
    }

    #[test]
    fn test_binary_search() {
        let arr = [1, 2, 3, 4, 5];
        assert_eq!(binary_search(&arr, &3), Some(2));
        assert_eq!(binary_search(&arr, &6), None);
    }
}
