// 日志模块
// 提供各种类型日志的生成功能

pub mod nginx;
pub mod pip;
pub mod npm;
pub mod docker;

use std::fmt;

/// 日志类型枚举
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LogType {
    /// Nginx 访问日志
    Nginx,
    /// pip 安装日志
    Pip,
    /// npm 安装日志
    Npm,
    /// Docker 拉取镜像日志
    Docker,
}

impl LogType {
    /// 获取所有可用的日志类型
    pub fn all() -> &'static [LogType] {
        &[LogType::Nginx, LogType::Pip, LogType::Npm, LogType::Docker]
    }

    /// 获取日志类型的中文名称
    pub fn name_cn(&self) -> &'static str {
        match self {
            LogType::Nginx => "Nginx 访问日志",
            LogType::Pip => "pip 安装日志",
            LogType::Npm => "npm 安装日志",
            LogType::Docker => "Docker 拉取镜像日志",
        }
    }

    /// 获取日志类型的英文标识
    pub fn as_str(&self) -> &'static str {
        match self {
            LogType::Nginx => "nginx",
            LogType::Pip => "pip",
            LogType::Npm => "npm",
            LogType::Docker => "docker",
        }
    }
}

impl fmt::Display for LogType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.as_str())
    }
}

/// 根据字符串解析日志类型
impl std::str::FromStr for LogType {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_lowercase().as_str() {
            "nginx" => Ok(LogType::Nginx),
            "pip" => Ok(LogType::Pip),
            "npm" => Ok(LogType::Npm),
            "docker" => Ok(LogType::Docker),
            _ => Err(format!("未知的日志类型: {}", s)),
        }
    }
}

/// 生成日志的trait
pub trait LogGenerator: Send + Sync {
    /// 生成单条日志
    fn generate(&self) -> String;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_log_type_all() {
        let types = LogType::all();
        assert_eq!(types.len(), 4);
    }

    #[test]
    fn test_log_type_name_cn() {
        assert_eq!(LogType::Nginx.name_cn(), "Nginx 访问日志");
        assert_eq!(LogType::Pip.name_cn(), "pip 安装日志");
        assert_eq!(LogType::Npm.name_cn(), "npm 安装日志");
        assert_eq!(LogType::Docker.name_cn(), "Docker 拉取镜像日志");
    }

    #[test]
    fn test_log_type_as_str() {
        assert_eq!(LogType::Nginx.as_str(), "nginx");
        assert_eq!(LogType::Pip.as_str(), "pip");
        assert_eq!(LogType::Npm.as_str(), "npm");
        assert_eq!(LogType::Docker.as_str(), "docker");
    }

    #[test]
    fn test_log_type_from_str() {
        assert_eq!("nginx".parse::<LogType>().unwrap(), LogType::Nginx);
        assert_eq!("pip".parse::<LogType>().unwrap(), LogType::Pip);
        assert_eq!("npm".parse::<LogType>().unwrap(), LogType::Npm);
        assert_eq!("docker".parse::<LogType>().unwrap(), LogType::Docker);
        assert!("unknown".parse::<LogType>().is_err());
    }

    #[test]
    fn test_log_type_case_insensitive() {
        assert_eq!("NGINX".parse::<LogType>().unwrap(), LogType::Nginx);
        assert_eq!("Pip".parse::<LogType>().unwrap(), LogType::Pip);
        assert_eq!("NPM".parse::<LogType>().unwrap(), LogType::Npm);
    }
}
