use analyzer_core::{
    config::Config,
    judge::Verdict,
    run::{self, Targets},
    store::Store,
};
use std::{path::PathBuf, process::ExitCode};

const USAGE: &str = "使い方:
  analyzer-core run  --config <設定> --store <保存先> --environment <環境> [--report <出力先>] [--target <プロジェクト>:<ファイル>]...
  analyzer-core show --store <保存先> --environment <環境> --project <プロジェクト>";

/// 終了コード: 0 は通過、1 は CI のエラー、2 は設定や使い方の誤り。
fn main() -> ExitCode {
    match main_inner() {
        Ok(Verdict::Error) => ExitCode::from(1),
        Ok(_) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("{message}");
            ExitCode::from(2)
        }
    }
}

fn main_inner() -> Result<Verdict, String> {
    let mut args = std::env::args().skip(1);
    let command = args.next().ok_or(USAGE)?;
    let (mut config, mut store, mut environment, mut report, mut project) =
        (None, None, None, None, None);
    let mut targets = Targets::new();
    while let Some(name) = args.next() {
        let value = args.next().ok_or(USAGE)?;
        match name.as_str() {
            "--config" => config = Some(PathBuf::from(value)),
            "--store" => store = Some(PathBuf::from(value)),
            "--environment" => environment = Some(value),
            "--report" => report = Some(PathBuf::from(value)),
            "--project" => project = Some(value),
            "--target" => {
                let (key, path) = value.split_once(':').ok_or(USAGE)?;
                targets
                    .entry(key.to_string())
                    .or_default()
                    .insert(path.to_string());
            }
            _ => return Err(USAGE.into()),
        }
    }
    let store = store.ok_or(USAGE)?;
    let environment = environment.ok_or(USAGE)?;
    match command.as_str() {
        "run" => {
            let config = Config::load(&config.ok_or(USAGE)?)?;
            let result = run::execute(&config, &environment, &store, &targets)?;
            for (project, c) in &result.changes {
                eprintln!(
                    "{project}: 差し替え {}、変更なし {}、削除 {}",
                    c.written, c.unchanged, c.removed
                );
            }
            let text = serde_json::to_string_pretty(&result.report).map_err(|e| e.to_string())?;
            match report {
                Some(path) => std::fs::write(&path, text + "\n")
                    .map_err(|e| format!("{}: {e}", path.display()))?,
                None => println!("{text}"),
            }
            Ok(result.report.verdict)
        }
        "show" => {
            let results = Store::new(&store, &environment)
                .load("latest", &project.ok_or(USAGE)?)
                .map_err(|e| e.to_string())?;
            for result in results.values() {
                println!("{result:#?}");
            }
            Ok(Verdict::Pass)
        }
        _ => Err(USAGE.into()),
    }
}
