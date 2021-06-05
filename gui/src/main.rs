use log::info;
use taranaki_cli::cliparsing::parse_command_line;
use taranaki_core::{base::logger, parser::TnkiParser};
use taranaki_gui::gui::Gui;

fn main() {
    let render_job = parse_command_line();

    logger::init();

    info!("Running in GUI mode");

    Gui::run(render_job)
}
