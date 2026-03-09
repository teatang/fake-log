// Nginx 日志生成器
// 生成模拟的 Nginx 访问日志

use colored::Colorize;
use rand::Rng;
use super::LogGenerator;

/// Nginx 日志生成器
pub struct NginxLogGenerator {
    /// HTTP 方法
    methods: Vec<&'static str>,
    /// 状态码
    status_codes: Vec<u16>,
    /// 请求路径
    paths: Vec<&'static str>,
    /// 用户代理
    user_agents: Vec<&'static str>,
    /// IP 地址段
    ip_ranges: Vec<(&'static str, &'static str)>,
}

impl NginxLogGenerator {
    /// 创建新的 Nginx 日志生成器
    pub fn new() -> Self {
        Self {
            methods: vec!["GET", "POST", "PUT", "DELETE", "HEAD"],
            status_codes: vec![200, 200, 200, 200, 301, 302, 304, 400, 401, 403, 404, 500, 502, 504],
            paths: vec![
                "/",
                "/index.html",
                "/api/users",
                "/api/products",
                "/api/orders",
                "/static/css/main.css",
                "/static/js/app.js",
                "/images/logo.png",
                "/favicon.ico",
                "/health",
                "/metrics",
            ],
            user_agents: vec![
                "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36",
                "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/537.36",
                "Mozilla/5.0 (X11; Linux x86_64) AppleWebKit/537.36",
                "curl/7.68.0",
                "PostmanRuntime/7.28.0",
            ],
            ip_ranges: vec![
                ("192.168.1", "192.168.1.10"),
                ("10.0.0", "10.0.0.50"),
                ("172.16.0", "172.16.0.20"),
            ],
        }
    }
}

impl Default for NginxLogGenerator {
    fn default() -> Self {
        Self::new()
    }
}

impl LogGenerator for NginxLogGenerator {
    fn generate(&self) -> String {
        let mut rng = rand::thread_rng();

        // 生成时间戳
        let hour = rng.gen_range(0..24);
        let minute = rng.gen_range(0..60);
        let second = rng.gen_range(0..60);
        let datetime = format!("09/Mar/2026:{:02}:{:02}:{:02} +0800", hour, minute, second);

        // 生成 IP 地址
        let (prefix, _) = self.ip_ranges[rng.gen_range(0..self.ip_ranges.len())];
        let ip_suffix = rng.gen_range(1..255);
        let ip = format!("{}.{}", prefix, ip_suffix);

        // 生成其他字段
        let method = self.methods[rng.gen_range(0..self.methods.len())];
        let path = self.paths[rng.gen_range(0..self.paths.len())];
        let status = self.status_codes[rng.gen_range(0..self.status_codes.len())];
        let bytes = rng.gen_range(100..50000);
        let response_time = rng.gen_range(0..1000);
        let _user_agent = self.user_agents[rng.gen_range(0..self.user_agents.len())];

        // 根据状态码选择颜色
        let status_color = match status {
            200..=299 => status.to_string().green(),
            300..=399 => status.to_string().yellow(),
            400..=499 => status.to_string().red(),
            500..=599 => status.to_string().red().bold(),
            _ => status.to_string().white(),
        };

        // 方法颜色
        let method_color = match method {
            "GET" => method.cyan(),
            "POST" => method.green(),
            "PUT" => method.yellow(),
            "DELETE" => method.red(),
            _ => method.white(),
        };

        // 组合日志行（带颜色）
        format!(
            r#"{} - - [{}] "{} {} HTTP/1.1" {} {} "-" "Mozilla/5.0" {}"#,
            ip.italic(),  // IP 地址用斜体
            datetime.dimmed(),  // 时间戳用暗淡色
            method_color,
            path.blue(),  // 路径用蓝色
            status_color,
            bytes.to_string().white(),
            response_time.to_string().dimmed()
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_nginx_log_generator_new() {
        let generator = NginxLogGenerator::new();
        assert!(!generator.methods.is_empty());
        assert!(!generator.status_codes.is_empty());
        assert!(!generator.paths.is_empty());
    }

    #[test]
    fn test_nginx_log_generate() {
        let generator = NginxLogGenerator::new();
        let log = generator.generate();

        // 验证日志格式包含必要字段
        assert!(log.contains(" - - ["));
        assert!(log.contains("GET ") || log.contains("POST ") || log.contains("PUT ") || log.contains("DELETE ") || log.contains("HEAD "));
        assert!(log.contains(" HTTP/1.1"));
    }

    #[test]
    fn test_nginx_log_format() {
        let generator = NginxLogGenerator::new();
        let log = generator.generate();

        // 验证日志格式: ip - - [timestamp] "METHOD path HTTP/1.1" status bytes "-" "user_agent" response_time
        let parts: Vec<&str> = log.split('"').collect();
        assert!(parts.len() >= 3);
    }
}
