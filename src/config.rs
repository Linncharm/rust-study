// 配置模块
// 提供配置管理功能

use serde::{Deserialize, Serialize};
use std::fs;
use std::path::Path;

/// 应用程序配置
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    pub app_name: String,
    pub version: String,
    pub debug: bool,
    pub port: u16,
    pub database: DatabaseConfig,
    pub logging: LoggingConfig,
}

/// 数据库配置
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DatabaseConfig {
    pub host: String,
    pub port: u16,
    pub username: String,
    pub password: String,
    pub database_name: String,
}

/// 日志配置
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LoggingConfig {
    pub level: String,
    pub file_path: Option<String>,
    pub max_file_size: Option<u64>,
    pub max_files: Option<u32>,
}

impl Default for Config {
    fn default() -> Self {
        Config {
            app_name: "Rust Study App".to_string(),
            version: "1.0.0".to_string(),
            debug: false,
            port: 8080,
            database: DatabaseConfig {
                host: "localhost".to_string(),
                port: 5432,
                username: "postgres".to_string(),
                password: "password".to_string(),
                database_name: "rust_study".to_string(),
            },
            logging: LoggingConfig {
                level: "info".to_string(),
                file_path: Some("logs/app.log".to_string()),
                max_file_size: Some(10 * 1024 * 1024), // 10MB
                max_files: Some(5),
            },
        }
    }
}

impl Config {
    /// 从文件加载配置
    pub fn from_file<P: AsRef<Path>>(path: P) -> Result<Self, Box<dyn std::error::Error>> {
        let content = fs::read_to_string(path)?;
        let config: Config = toml::from_str(&content)?;
        Ok(config)
    }

    /// 从JSON文件加载配置
    pub fn from_json_file<P: AsRef<Path>>(path: P) -> Result<Self, Box<dyn std::error::Error>> {
        let content = fs::read_to_string(path)?;
        let config: Config = serde_json::from_str(&content)?;
        Ok(config)
    }

    /// 保存配置到文件
    pub fn save_to_file<P: AsRef<Path>>(&self, path: P) -> Result<(), Box<dyn std::error::Error>> {
        let content = toml::to_string_pretty(self)?;
        fs::write(path, content)?;
        Ok(())
    }

    /// 保存配置到JSON文件
    pub fn save_to_json_file<P: AsRef<Path>>(&self, path: P) -> Result<(), Box<dyn std::error::Error>> {
        let content = serde_json::to_string_pretty(self)?;
        fs::write(path, content)?;
        Ok(())
    }

    /// 从环境变量加载配置
    pub fn from_env() -> Self {
        let mut config = Config::default();
        
        if let Ok(app_name) = std::env::var("APP_NAME") {
            config.app_name = app_name;
        }
        
        if let Ok(version) = std::env::var("APP_VERSION") {
            config.version = version;
        }
        
        if let Ok(debug) = std::env::var("DEBUG") {
            config.debug = debug.parse().unwrap_or(false);
        }
        
        if let Ok(port) = std::env::var("PORT") {
            config.port = port.parse().unwrap_or(8080);
        }
        
        if let Ok(db_host) = std::env::var("DB_HOST") {
            config.database.host = db_host;
        }
        
        if let Ok(db_port) = std::env::var("DB_PORT") {
            config.database.port = db_port.parse().unwrap_or(5432);
        }
        
        if let Ok(db_username) = std::env::var("DB_USERNAME") {
            config.database.username = db_username;
        }
        
        if let Ok(db_password) = std::env::var("DB_PASSWORD") {
            config.database.password = db_password;
        }
        
        if let Ok(db_name) = std::env::var("DB_NAME") {
            config.database.database_name = db_name;
        }
        
        if let Ok(log_level) = std::env::var("LOG_LEVEL") {
            config.logging.level = log_level;
        }
        
        config
    }

    /// 验证配置
    pub fn validate(&self) -> Result<(), String> {
        if self.app_name.is_empty() {
            return Err("应用名称不能为空".to_string());
        }
        
        if self.version.is_empty() {
            return Err("版本号不能为空".to_string());
        }
        
        if self.port == 0 {
            return Err("端口号不能为0".to_string());
        }
        
        if self.database.host.is_empty() {
            return Err("数据库主机不能为空".to_string());
        }
        
        if self.database.port == 0 {
            return Err("数据库端口不能为0".to_string());
        }
        
        if self.database.username.is_empty() {
            return Err("数据库用户名不能为空".to_string());
        }
        
        if self.database.database_name.is_empty() {
            return Err("数据库名称不能为空".to_string());
        }
        
        Ok(())
    }

    /// 获取数据库连接字符串
    pub fn get_database_url(&self) -> String {
        format!(
            "postgresql://{}:{}@{}:{}/{}",
            self.database.username,
            self.database.password,
            self.database.host,
            self.database.port,
            self.database.database_name
        )
    }

    /// 获取日志配置摘要
    pub fn get_logging_summary(&self) -> String {
        format!(
            "日志级别: {}, 文件路径: {:?}, 最大文件大小: {:?}MB, 最大文件数: {:?}",
            self.logging.level,
            self.logging.file_path,
            self.logging.max_file_size.map(|s| s / (1024 * 1024)),
            self.logging.max_files
        )
    }
}

/// 配置构建器
pub struct ConfigBuilder {
    config: Config,
}

impl ConfigBuilder {
    pub fn new() -> Self {
        ConfigBuilder {
            config: Config::default(),
        }
    }

    pub fn app_name(mut self, name: String) -> Self {
        self.config.app_name = name;
        self
    }

    pub fn version(mut self, version: String) -> Self {
        self.config.version = version;
        self
    }

    pub fn debug(mut self, debug: bool) -> Self {
        self.config.debug = debug;
        self
    }

    pub fn port(mut self, port: u16) -> Self {
        self.config.port = port;
        self
    }

    pub fn database_host(mut self, host: String) -> Self {
        self.config.database.host = host;
        self
    }

    pub fn database_port(mut self, port: u16) -> Self {
        self.config.database.port = port;
        self
    }

    pub fn database_username(mut self, username: String) -> Self {
        self.config.database.username = username;
        self
    }

    pub fn database_password(mut self, password: String) -> Self {
        self.config.database.password = password;
        self
    }

    pub fn database_name(mut self, name: String) -> Self {
        self.config.database.database_name = name;
        self
    }

    pub fn log_level(mut self, level: String) -> Self {
        self.config.logging.level = level;
        self
    }

    pub fn build(self) -> Config {
        self.config
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_default_config() {
        let config = Config::default();
        assert_eq!(config.app_name, "Rust Study App");
        assert_eq!(config.port, 8080);
        assert!(!config.debug);
    }

    #[test]
    fn test_config_validation() {
        let config = Config::default();
        assert!(config.validate().is_ok());
        
        let mut invalid_config = Config::default();
        invalid_config.app_name = String::new();
        assert!(invalid_config.validate().is_err());
    }

    #[test]
    fn test_database_url() {
        let config = Config::default();
        let url = config.get_database_url();
        assert!(url.contains("postgresql://"));
        assert!(url.contains("localhost"));
        assert!(url.contains("5432"));
    }

    #[test]
    fn test_config_builder() {
        let config = ConfigBuilder::new()
            .app_name("Test App".to_string())
            .version("2.0.0".to_string())
            .debug(true)
            .port(3000)
            .build();
        
        assert_eq!(config.app_name, "Test App");
        assert_eq!(config.version, "2.0.0");
        assert!(config.debug);
        assert_eq!(config.port, 3000);
    }

    #[test]
    fn test_from_env() {
        std::env::set_var("APP_NAME", "Env Test App");
        std::env::set_var("PORT", "9000");
        std::env::set_var("DEBUG", "true");
        
        let config = Config::from_env();
        assert_eq!(config.app_name, "Env Test App");
        assert_eq!(config.port, 9000);
        assert!(config.debug);
        
        // 清理环境变量
        std::env::remove_var("APP_NAME");
        std::env::remove_var("PORT");
        std::env::remove_var("DEBUG");
    }
}
