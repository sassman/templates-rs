mod views;

fn main() -> color_eyre::Result<()> {
    color_eyre::install()?;
    let terminal = ratatui::init();
    let result = views::counter_view::run(terminal);
    ratatui::restore();
    result
}
