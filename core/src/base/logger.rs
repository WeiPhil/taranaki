use env_logger::{fmt::Color, Builder, WriteStyle};

use std::io::Write;

pub use log::error;
pub use log::info;
pub use log::warn;

static mut INITIAL_MAX_LOG_LEVEL: log::LevelFilter = log::LevelFilter::Info;

pub fn init() {
    let env = env_logger::Env::default().filter_or("TARANAKI_LOG_LEVEL", "info");
    let mut builder = Builder::from_env(env);
    builder
        .write_style(WriteStyle::Auto)
        .format(|buf, record| {
            let mut level_style = buf.style();
            let mut code_style = buf.style();
            code_style.set_color(Color::Blue);

            match record.level() {
                log::Level::Trace => level_style.set_color(Color::Blue).set_bold(true),
                log::Level::Debug => level_style.set_color(Color::Blue).set_bold(true),
                log::Level::Info => level_style.set_color(Color::Green).set_bold(true),
                log::Level::Warn => level_style
                    .set_color(Color::Rgb(245, 182, 66))
                    .set_bold(true),
                log::Level::Error => level_style.set_color(Color::Red).set_bold(true),
            };

            writeln!(
                buf,
                "[{} {}:{}] {}",
                level_style.value(record.level()),
                code_style.value(record.module_path().unwrap()),
                code_style.value(record.line().unwrap()),
                record.args()
            )
        })
        .init();
    unsafe {
        INITIAL_MAX_LOG_LEVEL = log::max_level();
    }
}

pub fn set_error_level() {
    log::set_max_level(log::LevelFilter::Error)
}

pub fn set_initial_level() {
    unsafe { log::set_max_level(INITIAL_MAX_LOG_LEVEL) }
}
