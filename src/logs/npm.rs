// npm 日志生成器
// 生成模拟的 npm 安装日志

use colored::Colorize;
use rand::Rng;
use super::LogGenerator;

/// npm 日志生成器
pub struct NpmLogGenerator {
    /// npm 操作的阶段
    stages: Vec<&'static str>,
    /// 包名
    packages: Vec<&'static str>,
    /// 包版本
    versions: Vec<&'static str>,
}

impl NpmLogGenerator {
    /// 创建新的 npm 日志生成器
    pub fn new() -> Self {
        Self {
            stages: vec![
                "npm notice",
                "added",
                "removed",
                "changed",
                "found",
                "audited",
                "packages found",
                "removed",
                "up to date",
                "done",
            ],
            packages: vec![
                "express",
                "react",
                "vue",
                "axios",
                "lodash",
                "webpack",
                "vite",
                "typescript",
                "eslint",
                "prettier",
                "jest",
                "mocha",
                "webpack-cli",
                "@types/node",
                "mongoose",
                "express",
                "cors",
                "dotenv",
                "nodemon",
                "bcrypt",
            ],
            versions: vec![
                "4.18.2",
                "18.2.0",
                "3.4.0",
                "1.0.3",
                "2.0.0",
                "5.0.0",
                "4.0.0",
                "8.0.0",
                "16.0.0",
                "10.0.0",
            ],
        }
    }
}

impl Default for NpmLogGenerator {
    fn default() -> Self {
        Self::new()
    }
}

impl LogGenerator for NpmLogGenerator {
    fn generate(&self) -> String {
        let mut rng = rand::thread_rng();
        let stage = self.stages[rng.gen_range(0..self.stages.len())];
        let package = self.packages[rng.gen_range(0..self.packages.len())];
        let _version = self.versions[rng.gen_range(0..self.versions.len())];

        // 根据不同阶段生成不同格式的日志（带颜色）
        match stage {
            "npm notice" => {
                // npm 提示信息
                let notices = vec![
                    "New major version of npm available",
                    "New minor version of npm available",
                    "Run npm install -g npm@latest",
                ];
                format!("{}: {}", stage.yellow().dimmed(), notices[rng.gen_range(0..notices.len())].white())
            }
            "added" => {
                let count = rng.gen_range(1..50);
                format!(
                    "{} {} {} in {}",
                    "added".green().bold(),
                    count.to_string().cyan(),
                    "package(s)".white(),
                    format!("{}s", rng.gen_range(1..10)).dimmed()
                )
            }
            "removed" => {
                format!(
                    "{} {} {} in {}",
                    "removed".red(),
                    rng.gen_range(1..20).to_string().cyan(),
                    "package(s)".white(),
                    format!("{}s", rng.gen_range(1..5)).dimmed()
                )
            }
            "changed" => {
                format!(
                    "{} {} {} in {}",
                    "changed".yellow(),
                    rng.gen_range(1..20).to_string().cyan(),
                    "package(s)".white(),
                    format!("{}s", rng.gen_range(1..5)).dimmed()
                )
            }
            "found" => {
                format!(
                    "{} {} {} in {}",
                    "found".cyan(),
                    rng.gen_range(100..1000).to_string().green(),
                    "packages".white(),
                    format!("{}s", rng.gen_range(1..10)).dimmed()
                )
            }
            "audited" => {
                format!(
                    "{} {} {} in {}",
                    "audited".green(),
                    rng.gen_range(500..2000).to_string().green(),
                    "packages".white(),
                    format!("{}s", rng.gen_range(5..30)).dimmed()
                )
            }
            "packages found" => {
                format!(
                    "{}: {} {}",
                    "packages found".cyan(),
                    rng.gen_range(50..500).to_string().green(),
                    "packages".white()
                )
            }
            "up to date" => {
                format!("{}", "up to date".green())
            }
            "done" => {
                format!("{} in {}{}", "done".green().bold(), rng.gen_range(1..60).to_string().cyan(), "s".white())
            }
            _ => format!("{} {}", stage.white(), package.cyan()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_npm_log_generator_new() {
        let generator = NpmLogGenerator::new();
        assert!(!generator.stages.is_empty());
        assert!(!generator.packages.is_empty());
    }

    #[test]
    fn test_npm_log_generate() {
        let generator = NpmLogGenerator::new();
        let log = generator.generate();

        // 验证日志不为空
        assert!(!log.is_empty());
    }

    #[test]
    fn test_npm_log_format() {
        let generator = NpmLogGenerator::new();
        let log = generator.generate();

        // 验证日志包含 npm 相关关键词
        let valid_start = generator.stages.iter().any(|s| log.starts_with(s));
        assert!(valid_start, "Log should start with a valid stage: {}", log);
    }
}
