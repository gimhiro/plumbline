//! 模擬の接続プログラムを子プロセスとして起動し、受け渡しから判定までを確かめる。

use analyzer_core::{
    config::Config,
    judge::{Category, Decision, Report, Verdict},
    run::{self, RunResult, Targets},
    session::OwnerKey,
    store::{Results, Store},
};
use std::{
    collections::BTreeMap,
    fs,
    path::{Path, PathBuf},
};

struct Workspace {
    root: PathBuf,
}

impl Workspace {
    fn new(name: &str) -> Self {
        let root = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(root.join("src/skip")).unwrap();
        let workspace = Self { root };
        workspace.write("src/api.txt", "getItem\n");
        workspace.write("src/call.txt", "showItem\n");
        workspace.write("src/other.txt", "日本語の名前\n");
        workspace.write("src/skip/old.txt", "old\n");
        workspace
    }

    fn write(&self, path: &str, text: &str) {
        fs::write(self.root.join(path), text).unwrap();
    }

    fn run_with(&self, scenario: &str, store: &str, targets: &Targets) -> RunResult {
        let config = serde_json::json!({
            "revision": "r1",
            "environments": { "production": { "API_URL": "https://example.com" } },
            "projects": [{
                "key": "app",
                "language": "mock",
                "root": ".",
                "connector": [env!("CARGO_BIN_EXE_mock_connector"), scenario],
                "sources": ["src"],
                "extensions": ["txt"],
                "exclude": ["src/skip"],
                "capabilities": ["declarations", "references", "api_calls", "api_entries"],
                "timeout_seconds": if scenario == "hang" { 2 } else { 30 },
            }],
        });
        let path = self.root.join(format!("{scenario}.json"));
        fs::write(&path, config.to_string()).unwrap();
        let config = Config::load(&path).unwrap();
        run::execute(&config, "production", &self.root.join(store), targets).unwrap()
    }

    fn run(&self, scenario: &str) -> Report {
        self.run_with(scenario, "store", &Targets::new()).report
    }

    fn load(&self, area: &str) -> Results {
        Store::new(&self.root.join("store"), "production")
            .load(area, "app")
            .unwrap()
    }

    /// 保存先のすべてのファイルの相対パスと内容。
    fn stored(&self, store: &str) -> BTreeMap<String, Vec<u8>> {
        fn walk(base: &Path, dir: &Path, found: &mut BTreeMap<String, Vec<u8>>) {
            for entry in fs::read_dir(dir).unwrap() {
                let path = entry.unwrap().path();
                if path.is_dir() {
                    walk(base, &path, found);
                } else {
                    let name = path
                        .strip_prefix(base)
                        .unwrap()
                        .to_string_lossy()
                        .into_owned();
                    found.insert(name, fs::read(&path).unwrap());
                }
            }
        }
        let base = self.root.join(store);
        let mut found = BTreeMap::new();
        walk(&base, &base, &mut found);
        found
    }
}

fn scenario(name: &str) -> Report {
    Workspace::new(name).run(name)
}

fn find(report: &Report, category: Category) -> Vec<&Decision> {
    report
        .decisions
        .iter()
        .filter(|d| d.category == category)
        .collect()
}

/// 判定の結果と、分類に当たる判定が 1 件だけあることを確かめる。
#[track_caller]
fn expect(name: &str, verdict: Verdict, category: Category) -> (Report, Decision) {
    let report = scenario(name);
    assert_eq!(report.verdict, verdict, "{report:#?}");
    let found = find(&report, category);
    assert_eq!(found.len(), 1, "{report:#?}");
    let decision = found[0].clone();
    (report, decision)
}

fn file(path: &str) -> OwnerKey {
    OwnerKey::File(path.into())
}

#[test]
fn complete_result_passes_and_becomes_baseline() {
    let workspace = Workspace::new("complete");
    let report = workspace.run("ok");
    assert_eq!(report.verdict, Verdict::Pass, "{report:#?}");
    let call = find(&report, Category::ConnectionResolved);
    assert_eq!(call[0].related, ["app:src/api.txt#entry-item"]);
    assert_eq!(call[0].evidence, ["src/call.txt:0-8"]);
    let excluded = find(&report, Category::Excluded);
    assert_eq!(excluded[0].owner, "src/skip/old.txt");
    assert_eq!(excluded[0].verdict, Verdict::Recorded);
    assert_eq!(workspace.load("latest").len(), 4);
    assert_eq!(workspace.load("latest"), workspace.load("baseline"));
}

#[test]
fn same_input_gives_same_result() {
    let workspace = Workspace::new("same");
    let first = workspace.run_with("ok", "first", &Targets::new()).report;
    let second = workspace.run_with("ok", "second", &Targets::new()).report;
    // 届く順序が違っても同じ結果になる。
    let third = workspace
        .run_with("reordered", "third", &Targets::new())
        .report;
    let json = |r: &Report| serde_json::to_string(r).unwrap();
    assert_eq!(json(&first), json(&second));
    assert_eq!(json(&first), json(&third));
    assert_eq!(workspace.stored("first"), workspace.stored("second"));
    assert_eq!(workspace.stored("first"), workspace.stored("third"));
}

#[test]
fn replaces_only_the_changed_file() {
    let workspace = Workspace::new("replace");
    workspace.run("ok");
    let before = workspace.load("latest");
    workspace.write("src/other.txt", "renamed\n");
    let targets = Targets::from([("app".into(), ["src/other.txt".to_string()].into())]);
    let result = workspace.run_with("ok", "store", &targets);
    assert_eq!(result.report.verdict, Verdict::Pass, "{:#?}", result.report);
    let changes = &result.changes["app"];
    assert_eq!(
        (changes.written, changes.unchanged, changes.removed),
        (1, 3, 0)
    );
    let after = workspace.load("latest");
    assert_ne!(
        before[&file("src/other.txt")],
        after[&file("src/other.txt")]
    );
    assert_eq!(before[&file("src/api.txt")], after[&file("src/api.txt")]);
}

#[test]
fn removes_the_result_of_a_deleted_file() {
    let workspace = Workspace::new("remove");
    workspace.run("ok");
    fs::remove_file(workspace.root.join("src/other.txt")).unwrap();
    let result = workspace.run_with("ok", "store", &Targets::new());
    assert_eq!(result.changes["app"].removed, 1);
    assert!(
        !workspace
            .load("baseline")
            .contains_key(&file("src/other.txt"))
    );
}

#[test]
fn stale_stored_result_is_not_reused() {
    let workspace = Workspace::new("stale");
    workspace.run("ok");
    workspace.write("src/api.txt", "changed\n");
    let targets = Targets::from([("app".into(), ["src/other.txt".to_string()].into())]);
    let report = workspace.run_with("ok", "store", &targets).report;
    assert_eq!(report.verdict, Verdict::Error);
    assert!(
        find(&report, Category::AnalysisFailed)
            .iter()
            .all(|d| d.owner == "src/api.txt")
    );
}

#[test]
fn truncated_result_is_an_analysis_failure() {
    for name in ["truncated", "cut-message"] {
        let workspace = Workspace::new(name);
        workspace.run("ok");
        let baseline = workspace.load("baseline");
        let report = workspace.run(name);
        assert_eq!(report.verdict, Verdict::Error);
        // 全体の途切れと、途中だったファイルだけを失敗にし、ほかの結果は残す。
        let failed = find(&report, Category::AnalysisFailed);
        assert!(
            failed
                .iter()
                .any(|d| d.owner.is_empty() && d.reason.contains("途切れた"))
        );
        assert!(
            failed
                .iter()
                .all(|d| d.owner.is_empty() || d.owner == "src/other.txt")
        );
        let latest = workspace.load("latest");
        assert!(latest[&file("src/other.txt")].facts.is_empty());
        assert!(!latest[&file("src/api.txt")].facts.is_empty());
        assert_eq!(find(&report, Category::ConnectionResolved).len(), 1);
        assert_eq!(workspace.load("baseline"), baseline);
    }
}

#[test]
fn missing_run_end_crash_and_timeout_are_errors() {
    for (name, reason) in [
        ("no-run-end", "途切れた"),
        ("crash", "異常終了"),
        ("hang", "時間切れ"),
    ] {
        let report = scenario(name);
        assert_eq!(report.verdict, Verdict::Error, "{name}");
        let failed = find(&report, Category::AnalysisFailed);
        assert!(
            failed.iter().any(|d| d.reason.contains(reason)),
            "{name}: {report:#?}"
        );
    }
}

#[test]
fn malformed_result_is_rejected() {
    for name in [
        "bad-sequence",
        "wrong-digest",
        "invalid-resolution",
        "no-coverage",
    ] {
        let workspace = Workspace::new(name);
        let report = workspace.run(name);
        assert_eq!(report.verdict, Verdict::Error, "{name}");
        assert!(
            !find(&report, Category::AnalysisFailed).is_empty(),
            "{name}"
        );
        assert!(workspace.load("baseline").is_empty(), "{name}");
    }
}

#[test]
fn incompatible_connector_is_unsupported() {
    for name in ["old-protocol", "no-capability"] {
        let report = scenario(name);
        assert_eq!(report.verdict, Verdict::Error, "{name}");
        assert!(
            !find(&report, Category::AnalysisUnsupported).is_empty(),
            "{name}"
        );
    }
}

#[test]
fn parse_failure_shows_scope_and_keeps_other_files() {
    let workspace = Workspace::new("parse-failure");
    let report = workspace.run("parse-failure");
    assert_eq!(report.verdict, Verdict::Error);
    let failed = find(&report, Category::AnalysisFailed);
    assert_eq!(failed.len(), 4);
    assert!(failed.iter().all(|d| d.related == ["src/api.txt"]));
    assert_eq!(find(&report, Category::Diagnostic).len(), 1);
    // 入口がないのではなく、調べられなかったものとして区別する。
    assert!(find(&report, Category::ConnectionMissing).is_empty());
    assert_eq!(find(&report, Category::ConnectionUnavailable).len(), 1);
    assert!(
        !workspace.load("latest")[&file("src/other.txt")]
            .facts
            .is_empty()
    );
}

#[test]
fn missing_dependency_and_unsupported_syntax_are_distinguished() {
    let (report, decision) = expect(
        "missing-dependency",
        Verdict::Error,
        Category::DependencyMissing,
    );
    assert_eq!(decision.related, ["src/api.txt", "package:web-framework"]);
    assert_eq!(find(&report, Category::ConnectionUnavailable).len(), 1);
    assert!(find(&report, Category::AnalysisFailed).is_empty());
    expect("unsupported", Verdict::Error, Category::AnalysisUnsupported);
}

#[test]
fn undetermined_field_and_reference_pass_with_a_record() {
    for name in ["unknown-field", "unknown-reference"] {
        let report = scenario(name);
        assert_eq!(report.verdict, Verdict::Pass, "{name}: {report:#?}");
        let recorded: Vec<_> = report
            .decisions
            .iter()
            .filter(|d| d.reason.starts_with("コードからは決まらない"))
            .collect();
        assert!(!recorded.is_empty());
        assert!(recorded.iter().all(|d| d.verdict == Verdict::Recorded));
    }
    let report = scenario("unavailable-field");
    assert_eq!(report.verdict, Verdict::Error);
    assert!(!find(&report, Category::FieldUnavailable).is_empty());
}

#[test]
fn connections_are_judged_by_state() {
    use Category::*;
    let (_, conditional) = expect("conditional", Verdict::Pass, ConnectionConditional);
    assert_eq!(conditional.related.len(), 2);
    let (_, literal) = expect("literal-destination", Verdict::Pass, ConnectionResolved);
    assert_eq!(literal.related, ["app:src/api.txt#entry-latest"]);
    expect("no-entry", Verdict::Error, ConnectionMissing);
    expect("ambiguous", Verdict::Error, ConnectionUndetermined);
    expect("same-priority", Verdict::Error, ConnectionUndetermined);
    expect(
        "unknown-destination",
        Verdict::Error,
        ConnectionUndetermined,
    );
    expect("open-lookup", Verdict::Error, ConnectionUndetermined);
    expect(
        "unavailable-destination",
        Verdict::Error,
        ConnectionUnavailable,
    );
}
