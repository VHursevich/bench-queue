mod report;
use bench_queue::dispatch::POLICIES;
use std::io::{self, Read, Write};
use std::{env, process::ExitCode};

const HELP: &str = "bench-queue sweep MAX_BENCHES P95_WAIT_GOAL < repairs.tsv
bench-queue plan BENCHES fifo|shortest|deadline < repairs.tsv
Input rows: ticket arrival duration due (whole minutes).";

fn run() -> Result<String, String> {
    let args: Vec<_> = env::args().skip(1).collect();
    if args == ["--help"] || args == ["-h"] {
        return Ok(format!("{HELP}\n"));
    }
    if args.len() != 3 {
        return Err(HELP.into());
    }
    let count = args[1].parse().map_err(|_| "invalid bench count")?;
    let mut text = String::new();
    io::stdin()
        .read_to_string(&mut text)
        .map_err(|e| e.to_string())?;
    let work = report::Work::parse(&text)?;
    match args[0].as_str() {
        "plan" => work.plan(
            count,
            POLICIES
                .into_iter()
                .find(|p| p.label() == args[2])
                .ok_or("unknown policy")?,
        ),
        "sweep" => work.sweep(count, args[2].parse().map_err(|_| "invalid wait goal")?),
        _ => Err(HELP.into()),
    }
}
fn main() -> ExitCode {
    match run() {
        Ok(output) => match io::stdout().lock().write_all(output.as_bytes()) {
            Err(e) if e.kind() != io::ErrorKind::BrokenPipe => {
                eprintln!("{e}");
                ExitCode::from(2)
            }
            _ => ExitCode::SUCCESS,
        },
        Err(e) => {
            eprintln!("bench-queue: {e}");
            ExitCode::from(2)
        }
    }
}
