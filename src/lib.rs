// Rust 模块和包管理学习示例
// 展示Rust中模块系统的使用

// 声明模块
pub mod math;
pub mod utils;
pub mod config;

// 重新导出模块中的项目
pub use math::add;
pub use math::subtract;
pub use utils::format_name;

// 使用其他模块
use config::Config;

/// 主库函数
pub fn greet(name: &str) -> String {
    format!("你好, {}!", name)
}

/// 使用配置的示例函数
pub fn process_with_config(config: &Config) -> String {
    format!("处理配置: {:?}", config)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_greet() {
        assert_eq!(greet("世界"), "你好, 世界!");
    }

    #[test]
    fn test_math_operations() {
        assert_eq!(add(2, 3), 5);
        assert_eq!(subtract(5, 3), 2);
    }
}
