use std::io::{IsTerminal, Read};

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut stdin = String::new();
    if args.iter().any(|a| a == "--stdin") && !std::io::stdin().is_terminal() {
        let _ = std::io::stdin().read_to_string(&mut stdin);
    }
    let home = std::env::var_os("SURMATCH_HOME")
        .map(Into::into)
        .unwrap_or_else(|| {
            std::path::PathBuf::from(std::env::var_os("HOME").unwrap_or_default()).join(".surmatch")
        });
    let ctx = surmatch::Ctx {
        cwd: std::env::current_dir().expect("cwd"),
        home,
        stdin,
    };
    if args.first().map(String::as_str) == Some("watch") {
        // Live one-line progress for agents with no UI slot (Codex, Cursor, Gemini): run it in a split pane.
        let line = vec!["status".to_string(), "--line".to_string()];
        let mut last = String::new();
        loop {
            let o = surmatch::run(&line, &ctx);
            let now = if o.out.is_empty() {
                "surmatch: no active task\n".into()
            } else {
                o.out
            };
            if now != last {
                print!("{now}");
                last = now;
            }
            std::thread::sleep(std::time::Duration::from_secs(1));
        }
    }
    let o = surmatch::run(&args, &ctx);
    print!("{}", o.out);
    eprint!("{}", o.err);
    std::process::exit(o.code);
}
