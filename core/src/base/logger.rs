use env_logger::{
    fmt::style::{AnsiColor, Effects, RgbColor, Style},
    Builder, WriteStyle,
};

use std::io::Write;

pub use log::{error, info, warn};

static mut INITIAL_MAX_LOG_LEVEL: log::LevelFilter = log::LevelFilter::Info;

pub fn init() {
    let env = env_logger::Env::default().filter_or("TNKI_LOG", "info");
    let mut builder = Builder::from_env(env);
    builder
        .write_style(WriteStyle::Auto)
        .format(|buf, record| {
            let code_style = Style::new().fg_color(Some(AnsiColor::Blue.into()));

            let level_style = match record.level() {
                log::Level::Trace => Style::new().fg_color(Some(AnsiColor::Blue.into())).effects(Effects::BOLD),
                log::Level::Debug => Style::new().fg_color(Some(AnsiColor::Blue.into())).effects(Effects::BOLD),
                log::Level::Info => Style::new().fg_color(Some(AnsiColor::Green.into())).effects(Effects::BOLD),
                log::Level::Warn => Style::new()
                    .fg_color(Some(RgbColor(245, 182, 66).into()))
                    .effects(Effects::BOLD),
                log::Level::Error => Style::new().fg_color(Some(AnsiColor::Red.into())).effects(Effects::BOLD),
            };

            writeln!(
                buf,
                "[{level_style}{level}{level_style:#} {code_style}{module}:{line}{code_style:#}] {args}",
                level_style = level_style,
                level = record.level(),
                code_style = code_style,
                module = record.module_path().unwrap_or(""),
                line = record.line().unwrap_or(0),
                args = record.args()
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
