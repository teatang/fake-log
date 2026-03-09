// pip 日志生成器
// 生成模拟的 pip 安装日志

use colored::Colorize;
use rand::Rng;
use super::LogGenerator;

/// pip 日志生成器
pub struct PipLogGenerator {
    /// pip 操作的阶段
    stages: Vec<&'static str>,
    /// 包名
    packages: Vec<&'static str>,
    /// 包版本
    versions: Vec<&'static str>,
}

impl PipLogGenerator {
    /// 创建新的 pip 日志生成器
    pub fn new() -> Self {
        Self {
            stages: vec![
                "Collecting",
                "Downloading",
                "Installing",
                "Building",
                "Running setup.py",
                "Requirement already satisfied",
                "Successfully installed",
                "Skipping install",
                "Using cached",
            ],
            packages: vec![
                "numpy",
                "pandas",
                "requests",
                "flask",
                "django",
                "pytest",
                "black",
                "ruff",
                "mypy",
                "pillow",
                "scipy",
                "scikit-learn",
                "tensorflow",
                "torch",
                "fastapi",
                "uvicorn",
                "pydantic",
                "sqlalchemy",
                "celery",
                "redis",
            ],
            versions: vec![
                "1.24.0",
                "2.0.0",
                "1.21.6",
                "3.0.0",
                "4.1.0",
                "2.2.0",
                "1.5.0",
                "3.1.0",
                "0.9.0",
                "0.10.0",
            ],
        }
    }
}

impl Default for PipLogGenerator {
    fn default() -> Self {
        Self::new()
    }
}

impl LogGenerator for PipLogGenerator {
    fn generate(&self) -> String {
        let mut rng = rand::thread_rng();
        let stage = self.stages[rng.gen_range(0..self.stages.len())];

        let package = self.packages[rng.gen_range(0..self.packages.len())];
        let version = self.versions[rng.gen_range(0..self.versions.len())];

        // 根据不同阶段生成不同格式的日志（带颜色）
        match stage {
            "Collecting" | "Using cached" => {
                format!("{} {}=={}", stage.yellow(), package.cyan(), version.green())
            }
            "Downloading" => {
                let size = rng.gen_range(100..50000);
                format!(
                    "{} {}={} ({}{})",
                    "Downloading".yellow(),
                    package.cyan(),
                    version.green(),
                    size.to_string().white(),
                    " kB".dimmed()
                )
            }
            "Installing" | "Building" => {
                format!("{}: {}", stage.cyan(), package.cyan().bold())
            }
            "Running setup.py" => {
                format!("{} install for {}...", stage.dimmed(), package.cyan().bold())
            }
            "Requirement already satisfied" | "Skipping install" => {
                format!("{}: {}", stage.green(), package.cyan())
            }
            "Successfully installed" => {
                format!("{} {}-{}", stage.green().bold(), package.cyan().bold(), version.green())
            }
            _ => format!("{} {}", stage.white(), package.cyan()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_pip_log_generator_new() {
        let generator = PipLogGenerator::new();
        assert!(!generator.stages.is_empty());
        assert!(!generator.packages.is_empty());
    }

    #[test]
    fn test_pip_log_generate() {
        let generator = PipLogGenerator::new();
        let log = generator.generate();

        // 验证日志不为空
        assert!(!log.is_empty());

        // 验证日志包含 pip 相关关键词
        let valid_start = generator.stages.iter().any(|s| log.starts_with(s));
        assert!(valid_start, "Log should start with a valid stage: {}", log);
    }

    #[test]
    fn test_pip_log_contains_package() {
        let generator = PipLogGenerator::new();
        let log = generator.generate();

        // 验证日志包含包名
        let contains_package = generator.packages.iter().any(|p| log.contains(p));
        assert!(contains_package, "Log should contain a package name: {}", log);
    }
}
