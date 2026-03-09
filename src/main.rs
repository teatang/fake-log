// fake-log - 模拟日志输出工具
// 用于在终端显示各种类型的日志，营造"正在工作"的假象

mod logs;

use clap::{Parser, ValueEnum};
use colored::control;
use logs::{LogGenerator, LogType};
use logs::nginx::NginxLogGenerator;
use logs::pip::PipLogGenerator;
use logs::npm::NpmLogGenerator;
use logs::docker::DockerLogGenerator;
use std::thread;
use std::time::Duration;
use std::sync::Arc;
use rand::{Rng, thread_rng};

/// 命令行参数结构体
#[derive(Parser, Debug)]
#[command(name = "fake-log")]
#[command(version = "0.1.0")]
#[command(about = "在终端持续打印各种类型的日志，营造工作的假象", long_about = None)]
struct Args {
    /// 显示可用的日志类型
    #[arg(short = 'L', long)]
    list: bool,

    /// 选择日志类型 (nginx/pip/npm/docker)
    #[arg(short = 't', long = "type", default_value = "nginx")]
    #[arg(value_enum)]
    log_type: LogTypeArg,
}

/// 日志类型参数枚举
#[derive(Debug, Clone, ValueEnum)]
enum LogTypeArg {
    /// Nginx 日志
    Nginx,
    /// pip 安装日志
    Pip,
    /// npm 安装日志
    Npm,
    /// Docker 拉取日志
    Docker,
}

impl From<LogTypeArg> for LogType {
    fn from(arg: LogTypeArg) -> Self {
        match arg {
            LogTypeArg::Nginx => LogType::Nginx,
            LogTypeArg::Pip => LogType::Pip,
            LogTypeArg::Npm => LogType::Npm,
            LogTypeArg::Docker => LogType::Docker,
        }
    }
}

/// 根据日志类型创建对应的生成器
fn create_generator(log_type: LogType) -> Arc<dyn LogGenerator> {
    match log_type {
        LogType::Nginx => Arc::new(NginxLogGenerator::new()),
        LogType::Pip => Arc::new(PipLogGenerator::new()),
        LogType::Npm => Arc::new(NpmLogGenerator::new()),
        LogType::Docker => Arc::new(DockerLogGenerator::new()),
    }
}

/// 显示所有可用的日志类型
fn show_log_types() {
    println!("可用的日志类型:");
    for log_type in LogType::all() {
        println!("  {}  - {}", log_type.as_str(), log_type.name_cn());
    }
}

fn main() {
    // 强制启用颜色输出
    control::set_override(true);

    let args = Args::parse();

    // 处理 --list 参数
    if args.list {
        show_log_types();
        return;
    }

    // 默认行为：持续打印日志
    let log_type: LogType = args.log_type.into();
    let generator = create_generator(log_type);

    println!("开始打印 {} 日志 (按 Ctrl+C 停止)...", log_type.name_cn());
    println!();

    // 持续生成日志
    loop {
        println!("{}", generator.generate());
        // 随机间隔 0.1-1 秒
        let interval = thread_rng().gen_range(100..1000);
        thread::sleep(Duration::from_millis(interval));
    }
}
