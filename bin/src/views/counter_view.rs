use ratatui::{
    crossterm::event::{self, Event, KeyCode, KeyEventKind},
    style::Stylize,
    widgets::Paragraph,
    DefaultTerminal, Frame,
};

/// Application state for the counter view.
pub struct Model {
    pub counter: i64,
    pub should_quit: bool,
}

/// Events the counter view can handle.
pub enum Message {
    Increment,
    Decrement,
    Quit,
}

impl Model {
    pub fn new() -> Self {
        Self {
            counter: 0,
            should_quit: false,
        }
    }
}

impl Default for Model {
    fn default() -> Self {
        Self::new()
    }
}

pub fn run(mut terminal: DefaultTerminal) -> color_eyre::Result<()> {
    let mut model = Model::new();

    loop {
        terminal.draw(|frame| view(&model, frame))?;

        if let Some(msg) = handle_event()? {
            model = update(model, msg);
        }

        if model.should_quit {
            break;
        }
    }

    Ok(())
}

fn handle_event() -> color_eyre::Result<Option<Message>> {
    if let Event::Key(key) = event::read()? {
        if key.kind != KeyEventKind::Press {
            return Ok(None);
        }
        let msg = match key.code {
            KeyCode::Char('q') | KeyCode::Esc => Some(Message::Quit),
            KeyCode::Char('k') | KeyCode::Up => Some(Message::Increment),
            KeyCode::Char('j') | KeyCode::Down => Some(Message::Decrement),
            _ => None,
        };
        return Ok(msg);
    }
    Ok(None)
}

fn update(mut model: Model, msg: Message) -> Model {
    match msg {
        Message::Increment => model.counter += 1,
        Message::Decrement => model.counter -= 1,
        Message::Quit => model.should_quit = true,
    }
    model
}

fn view(model: &Model, frame: &mut Frame) {
    let text = format!(
        "Counter: {}\n\nUse k/Up to increment, j/Down to decrement, q to quit",
        model.counter
    );
    let paragraph = Paragraph::new(text).centered().bold();
    frame.render_widget(paragraph, frame.area());
}
