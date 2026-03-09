// Docker 日志生成器
// 生成模拟的 Docker 拉取镜像日志

use colored::Colorize;
use rand::Rng;
use super::LogGenerator;

/// Docker 日志生成器
pub struct DockerLogGenerator {
    /// Docker 操作的阶段
    stages: Vec<&'static str>,
    /// 镜像名称
    images: Vec<&'static str>,
    /// 标签
    tags: Vec<&'static str>,
}

impl DockerLogGenerator {
    /// 创建新的 Docker 日志生成器
    pub fn new() -> Self {
        Self {
            stages: vec![
                "Pulling from library",
                "Pulling image layer",
                "Downloading",
                "Download complete",
                "Extracting",
                "Extraction complete",
                "Verifying Checksum",
                "Pull complete",
                "Status:",
                "already exists",
                "already exists",
                "already exists",
                "already exists",
            ],
            images: vec![
                "nginx",
                "ubuntu",
                "redis",
                "postgres",
                "mysql",
                "node",
                "python",
                "golang",
                "alpine",
                "mysql",
                "mongo",
                "elasticsearch",
                "rabbitmq",
                "jenkins",
                "python",
            ],
            tags: vec![
                "latest",
                "1.21",
                "3.8",
                "14",
                "18.04",
                "16.04",
                "20.04",
                "1.0",
                "stable",
            ],
        }
    }
}

impl Default for DockerLogGenerator {
    fn default() -> Self {
        Self::new()
    }
}

impl LogGenerator for DockerLogGenerator {
    fn generate(&self) -> String {
        let mut rng = rand::thread_rng();
        let stage = self.stages[rng.gen_range(0..self.stages.len())];
        let image = self.images[rng.gen_range(0..self.images.len())];
        let tag = self.tags[rng.gen_range(0..self.tags.len())];

        // 根据不同阶段生成不同格式的日志（带颜色）
        match stage {
            "Pulling from library" => {
                format!("{}: {}", stage.blue(), image.cyan().bold())
            }
            "Pulling image layer" => {
                let layer = rng.gen_range(1..20);
                format!("{}: {}", "Pulling image layer".blue(), layer.to_string().cyan())
            }
            "Downloading" => {
                let size = rng.gen_range(1..100);
                let total = size + rng.gen_range(1..50);
                format!(
                    "{}: {}{} / {}{}",
                    "Downloading".yellow(),
                    size.to_string().green(),
                    " MB".dimmed(),
                    total.to_string().green(),
                    " MB".dimmed()
                )
            }
            "Download complete" => {
                format!("{}", "Download complete".green().bold())
            }
            "Extracting" => {
                format!("{}...", "Extracting".blue())
            }
            "Extraction complete" => {
                format!("{}", "Extraction complete".green().bold())
            }
            "Verifying Checksum" => {
                format!("{}...", "Verifying Checksum".yellow())
            }
            "Pull complete" => {
                let layer_count = rng.gen_range(5..30);
                format!("{}: {} {}", "Pull complete".green().bold(), layer_count.to_string().cyan(), "layers".white())
            }
            "Status:" => {
                format!(
                    "{} Image {}:{}{} up to date",
                    "Status:".cyan(),
                    image.cyan().bold(),
                    ":".white(),
                    tag.green()
                )
            }
            "already exists" => {
                let layer_id = format!("{:x}", rng.gen_range(0..0xffffff));
                format!("{}: {}{}", "already exists".dimmed(), "sha256:".dimmed(), layer_id.yellow())
            }
            _ => format!("{} {}", stage.white(), image.cyan()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_docker_log_generator_new() {
        let generator = DockerLogGenerator::new();
        assert!(!generator.stages.is_empty());
        assert!(!generator.images.is_empty());
    }

    #[test]
    fn test_docker_log_generate() {
        let generator = DockerLogGenerator::new();
        let log = generator.generate();

        // 验证日志不为空
        assert!(!log.is_empty());
    }

    #[test]
    fn test_docker_log_format() {
        let generator = DockerLogGenerator::new();
        let log = generator.generate();

        // 验证日志包含 Docker 相关关键词
        let valid_start = generator.stages.iter().any(|s| log.starts_with(s));
        assert!(valid_start, "Log should start with a valid stage: {}", log);
    }
}
