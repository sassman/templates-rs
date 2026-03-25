mod tasks;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();

    let Some(task_name) = args.first() else {
        eprintln!("Usage: cargo xtask <task> [args...]");
        eprintln!();
        eprintln!("Available tasks:");
        eprintln!("  get-started    A sample task to get you started");
        std::process::exit(1);
    };

    let remaining: Vec<String> = args[1..].to_vec();

    match task_name.as_str() {
        "get-started" => tasks::get_started::run(remaining),
        _ => {
            eprintln!("Unknown task: {task_name}");
            std::process::exit(1);
        }
    }
}
