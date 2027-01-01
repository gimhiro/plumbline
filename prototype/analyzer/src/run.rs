//! 1 つの環境について、解析の依頼、結果の差し替え、判定を順に行う。

use crate::{
    config::{Config, Inputs, ProjectConfig},
    digest,
    judge::{self, Report, Snapshot},
    proto::{connector::v1::*, store::v1::OwnerResult},
    session::{self, Collected, Outcome, OwnerKey},
    store::{Changes, Results, Store},
};
use std::{
    collections::{BTreeMap, BTreeSet},
    path::Path,
    time::Duration,
};

/// プロジェクトごとの、解析し直すファイル。指定がないプロジェクトはすべてのファイルを解析する。
pub type Targets = BTreeMap<String, BTreeSet<String>>;

pub struct RunResult {
    pub report: Report,
    /// `latest` での変更の件数。前回の状態によって変わるため、報告には含めない。
    pub changes: BTreeMap<String, Changes>,
}

pub fn execute(
    config: &Config,
    environment: &str,
    store_root: &Path,
    targets: &Targets,
) -> Result<RunResult, String> {
    let settings = config
        .environments
        .get(environment)
        .ok_or_else(|| format!("設定にない環境: {environment}"))?;
    if let Some(key) = targets
        .keys()
        .find(|k| !config.projects.iter().any(|p| &p.key == *k))
    {
        return Err(format!("設定にないプロジェクト: {key}"));
    }
    let store = Store::new(store_root, environment);
    let environment = Environment {
        key: environment.to_string(),
        settings: pairs(settings, |name, value| Setting { name, value }),
    };
    let mut snapshots = Vec::new();
    let mut changes = BTreeMap::new();
    for project in &config.projects {
        let snapshot = analyze(
            project,
            &config.revision,
            &environment,
            &store,
            targets.get(&project.key),
        )
        .map_err(|e| format!("{}: {e}", project.key))?;
        let replaced = store
            .replace("latest", &project.key, &snapshot.results)
            .map_err(|e| e.to_string())?;
        changes.insert(project.key.clone(), replaced);
        // 不完全な結果は、次回の比較の基準にしない。
        if judge::is_complete(&snapshot) {
            store
                .replace("baseline", &project.key, &snapshot.results)
                .map_err(|e| e.to_string())?;
        }
        snapshots.push(snapshot);
    }
    let report = judge::judge(&config.revision, &environment.key, &snapshots);
    Ok(RunResult { report, changes })
}

fn pairs<T>(map: &BTreeMap<String, String>, make: impl Fn(String, String) -> T) -> Vec<T> {
    map.iter()
        .map(|(k, v)| make(k.clone(), v.clone()))
        .collect()
}

fn analyze(
    project: &ProjectConfig,
    revision: &str,
    environment: &Environment,
    store: &Store,
    targets: Option<&BTreeSet<String>>,
) -> Result<Snapshot, String> {
    let inputs = project.inputs().map_err(|e| e.to_string())?;
    let baseline = store
        .load("baseline", &project.key)
        .map_err(|e| e.to_string())?;
    let required = project.capabilities()?;
    let sources: BTreeSet<String> = inputs
        .files
        .iter()
        .filter(|(_, input)| input.role == InputRole::Source)
        .map(|(path, _)| path.clone())
        .collect();
    let target_files = match targets {
        Some(targets) => {
            if let Some(path) = targets.iter().find(|p| !sources.contains(*p)) {
                return Err(format!("解析の対象にないファイル: {path}"));
            }
            targets.clone()
        }
        None => sources.clone(),
    };
    let root = std::path::absolute(&project.root).map_err(|e| e.to_string())?;
    let mut request = AnalyzeRequest {
        revision: revision.to_string(),
        project: Some(Project {
            key: project.key.clone(),
            language: project.language.clone(),
            root: root.to_str().ok_or("root が UTF-8 でない")?.to_string(),
            files: inputs
                .files
                .iter()
                .map(|(path, input)| InputFile {
                    path: path.clone(),
                    content_digest: input.digest.clone(),
                    role: input.role.into(),
                })
                .collect(),
            excluded_files: inputs.excluded.keys().cloned().collect(),
            options_json: project.options.to_string(),
        }),
        environment: Some(environment.clone()),
        rules: pairs(&project.rules, |name, version| ToolVersion {
            name,
            version,
        }),
        required_capabilities: required.iter().map(|c| (*c).into()).collect(),
        target_files: target_files.iter().cloned().collect(),
        ..Default::default()
    };
    compare(&mut request, &sources, &inputs, &baseline);

    let timeout = Duration::from_secs(project.timeout_seconds);
    let mut outcome = session::run(
        &project.connector,
        &project.base,
        request.clone(),
        &inputs.files,
        timeout,
    );
    if outcome.failure.is_none() && changed_during_run(project, &inputs) {
        outcome.failure = Some("解析中に入力のファイルが変わった".into());
    }
    let context = context_digest(&outcome, &request, &inputs);
    let results = assemble(
        project,
        &inputs,
        &sources,
        &target_files,
        &outcome,
        baseline,
        &context,
        targets.is_some(),
    );
    Ok(Snapshot {
        project: project.key.clone(),
        failure: outcome.failure.or(outcome.unsupported),
        results,
    })
}

fn compare(
    request: &mut AnalyzeRequest,
    sources: &BTreeSet<String>,
    inputs: &Inputs,
    baseline: &Results,
) {
    for path in sources {
        match baseline.get(&OwnerKey::File(path.clone())) {
            Some(old) if !old.excluded => {
                if old.input_digest != inputs.files[path].digest {
                    request.changed_files.push(path.clone());
                }
            }
            _ => request.added_files.push(path.clone()),
        }
    }
    for (key, old) in baseline {
        if let OwnerKey::File(path) = key
            && !old.excluded
            && !sources.contains(path)
        {
            request.removed_files.push(path.clone());
        }
    }
}

fn changed_during_run(project: &ProjectConfig, before: &Inputs) -> bool {
    let list = |inputs: &Inputs| -> Vec<(String, String)> {
        let files = inputs.files.iter().chain(&inputs.excluded);
        files
            .map(|(path, input)| (path.clone(), input.digest.clone()))
            .collect()
    };
    project
        .inputs()
        .map_or(true, |after| list(&after) != list(before))
}

/// ファイルの内容のほかに結果を左右する条件。違う場合は保存した結果を使わない。
fn context_digest(outcome: &Outcome, request: &AnalyzeRequest, inputs: &Inputs) -> String {
    let configs: Vec<_> = inputs
        .files
        .iter()
        .filter(|(_, input)| input.role == InputRole::Config)
        .map(|(path, input)| (path, &input.digest))
        .collect();
    let options = request.project.as_ref().map(|p| &p.options_json);
    let text = format!(
        "{:?}",
        (
            &outcome.hello,
            &request.environment,
            &request.rules,
            &request.required_capabilities,
            options,
            configs,
        )
    );
    digest(text.as_bytes())
}

#[allow(clippy::too_many_arguments)]
fn assemble(
    project: &ProjectConfig,
    inputs: &Inputs,
    sources: &BTreeSet<String>,
    target_files: &BTreeSet<String>,
    outcome: &Outcome,
    mut baseline: Results,
    context: &str,
    partial: bool,
) -> Results {
    let required = project.capabilities().unwrap_or_default();
    let failed = |state: CoverageState, cause: &str| Collected {
        coverage: required
            .iter()
            .map(|c| Coverage {
                capability: (*c).into(),
                state: state.into(),
                cause: cause.to_string(),
                ..Default::default()
            })
            .collect(),
        ..Default::default()
    };
    let store = |key: &OwnerKey, input_digest: &str, collected: Collected| {
        let mut result = OwnerResult {
            project: project.key.clone(),
            owner: Some(key.to_proto()),
            input_digest: input_digest.to_string(),
            context_digest: context.to_string(),
            excluded: false,
            facts: collected.facts,
            dependencies: collected.dependencies,
            lookups: collected.lookups,
            diagnostics: collected.diagnostics,
            coverage: collected.coverage,
        };
        for capability in &required {
            if !result
                .coverage
                .iter()
                .any(|c| c.capability() == *capability)
            {
                result.coverage.push(Coverage {
                    capability: (*capability).into(),
                    state: CoverageState::Failed.into(),
                    cause: "解析の状態の報告がない".into(),
                    ..Default::default()
                });
            }
        }
        sort(&mut result);
        result
    };

    let mut results = Results::new();
    for path in sources {
        let key = OwnerKey::File(path.clone());
        let input_digest = &inputs.files[path].digest;
        let result = if !target_files.contains(path) {
            match baseline.remove(&key) {
                Some(old) if old.input_digest == *input_digest && old.context_digest == context => {
                    old
                }
                _ => store(
                    &key,
                    input_digest,
                    failed(
                        CoverageState::Failed,
                        "保存した結果が現在の内容か解析の条件と合わない",
                    ),
                ),
            }
        } else if let Some(collected) = outcome.complete.get(&key) {
            store(&key, input_digest, collected.clone())
        } else {
            let (state, cause) = if let Some(reason) = &outcome.unsupported {
                (CoverageState::Unsupported, reason.as_str())
            } else if let Some(reason) = outcome.invalid.get(&key) {
                (CoverageState::Failed, reason.as_str())
            } else {
                (
                    CoverageState::Failed,
                    "ファイルの結果が最後まで届いていない",
                )
            };
            store(&key, input_digest, failed(state, cause))
        };
        results.insert(key, result);
    }
    if partial {
        for (key, old) in baseline {
            if matches!(key, OwnerKey::Rule(_)) && old.context_digest == context {
                results.insert(key, old);
            }
        }
    }
    for (key, collected) in &outcome.complete {
        if matches!(key, OwnerKey::Rule(_)) {
            results.insert(key.clone(), store(key, "", collected.clone()));
        }
    }
    for (key, reason) in &outcome.invalid {
        if matches!(key, OwnerKey::Rule(_)) {
            results.insert(
                key.clone(),
                store(key, "", failed(CoverageState::Failed, reason)),
            );
        }
    }
    for (path, input) in &inputs.excluded {
        let key = OwnerKey::File(path.clone());
        let result = OwnerResult {
            project: project.key.clone(),
            owner: Some(key.to_proto()),
            input_digest: input.digest.clone(),
            excluded: true,
            ..Default::default()
        };
        results.insert(key, result);
    }
    results
}

/// 届いた順序によらず、同じ内容を同じ形で保存する。
fn sort(result: &mut OwnerResult) {
    result.facts.sort_by(|a, b| a.local_key.cmp(&b.local_key));
    result.lookups.sort_by(|a, b| a.key.cmp(&b.key));
    result.coverage.sort_by_key(|c| c.capability);
    result.dependencies.sort_by_cached_key(|d| format!("{d:?}"));
    result.diagnostics.sort_by_cached_key(|d| format!("{d:?}"));
}
