//! 接続プログラムの起動と、分割された結果の受け取り。

use crate::{PROTOCOL_VERSION, config::Input, frame, proto::connector::v1::*};
use std::{
    collections::{BTreeMap, BTreeSet},
    io::BufReader,
    path::Path,
    process::{Child, Command, Stdio},
    sync::mpsc::{Receiver, RecvTimeoutError, channel},
    thread,
    time::{Duration, Instant},
};

/// `Owner` を並べ替えと比較に使える形にしたもの。
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum OwnerKey {
    File(String),
    Rule(String),
}

impl OwnerKey {
    pub fn from_proto(owner: Option<&Owner>) -> Option<Self> {
        match owner?.kind.as_ref()? {
            owner::Kind::File(path) => Some(Self::File(path.clone())),
            owner::Kind::ProjectRule(name) => Some(Self::Rule(name.clone())),
        }
    }

    pub fn to_proto(&self) -> Owner {
        Owner {
            kind: Some(match self {
                Self::File(path) => owner::Kind::File(path.clone()),
                Self::Rule(name) => owner::Kind::ProjectRule(name.clone()),
            }),
        }
    }

    pub fn label(&self) -> String {
        match self {
            Self::File(path) => path.clone(),
            Self::Rule(name) => format!("rule:{name}"),
        }
    }
}

#[derive(Clone, Default)]
pub struct Collected {
    pub facts: Vec<Fact>,
    pub dependencies: Vec<Dependency>,
    pub lookups: Vec<Lookup>,
    pub diagnostics: Vec<Diagnostic>,
    pub coverage: Vec<Coverage>,
    pub(crate) chunks: u32,
    pub(crate) ended: bool,
}

#[derive(Default)]
pub struct Outcome {
    pub hello: Option<Hello>,
    /// 終わりまで受け取り、形式の確認を通った結果。
    pub complete: BTreeMap<OwnerKey, Collected>,
    /// 結果の形式に誤りがあった単位と原因。
    pub invalid: BTreeMap<OwnerKey, String>,
    /// 接続プログラムが使えない、または依頼した断片の種類を扱えない。
    pub unsupported: Option<String>,
    /// 起動の失敗、途切れ、時間切れなど、全体に関わる失敗。
    pub failure: Option<String>,
}

struct Process(Child);

impl Drop for Process {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

type Incoming = Receiver<std::io::Result<Option<ConnectorMessage>>>;

pub fn run(
    command: &[String],
    directory: &Path,
    request: AnalyzeRequest,
    inputs: &BTreeMap<String, Input>,
    timeout: Duration,
) -> Outcome {
    let mut outcome = Outcome::default();
    let mut partial = BTreeMap::new();
    if let Err(failure) = exchange(
        command,
        directory,
        &request,
        inputs,
        timeout,
        &mut outcome,
        &mut partial,
    ) {
        outcome.failure = Some(failure);
    }
    for (owner, collected) in partial {
        if collected.ended && !outcome.invalid.contains_key(&owner) {
            outcome.complete.insert(owner, collected);
        }
    }
    outcome
}

fn exchange(
    command: &[String],
    directory: &Path,
    request: &AnalyzeRequest,
    inputs: &BTreeMap<String, Input>,
    timeout: Duration,
    outcome: &mut Outcome,
    partial: &mut BTreeMap<OwnerKey, Collected>,
) -> Result<(), String> {
    let deadline = Instant::now() + timeout;
    // 標準エラー出力は接続プログラムの記録として、そのまま表示する。
    let mut process = Process(
        Command::new(&command[0])
            .args(&command[1..])
            .current_dir(directory)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .map_err(|e| format!("接続プログラムを起動できない: {e}"))?,
    );
    let mut stdin = process.0.stdin.take().expect("piped");
    let mut stdout = BufReader::new(process.0.stdout.take().expect("piped"));
    let (sender, receiver) = channel();
    thread::spawn(move || {
        loop {
            let message = frame::read::<ConnectorMessage>(&mut stdout);
            let last = !matches!(message, Ok(Some(_)));
            if sender.send(message).is_err() || last {
                break;
            }
        }
    });

    let Some(connector_message::Body::Hello(hello)) = next(&receiver, deadline)? else {
        return Err("最初のメッセージが Hello でない".into());
    };
    outcome.hello = Some(hello.clone());
    if hello.protocol_version != PROTOCOL_VERSION {
        outcome.unsupported = Some(format!(
            "受け渡しの形式の版が合わない: 基幹部分 {PROTOCOL_VERSION}、接続プログラム {}",
            hello.protocol_version
        ));
        return Ok(());
    }
    let missing: Vec<_> = request
        .required_capabilities
        .iter()
        .filter(|c| !hello.capabilities.contains(c))
        .map(|c| capability_name(*c))
        .collect();
    if !missing.is_empty() {
        outcome.unsupported = Some(format!(
            "接続プログラムが扱えない断片の種類: {}",
            missing.join("、")
        ));
        return Ok(());
    }

    let bytes = request.clone();
    // 依頼を読まない接続プログラムで止まらないよう、別のスレッドで書く。
    thread::spawn(move || {
        let _ = frame::write(&mut stdin, &bytes);
    });

    let targets: BTreeSet<_> = request.target_files.iter().cloned().collect();
    let mut ended = 0u32;
    loop {
        match next(&receiver, deadline)? {
            Some(connector_message::Body::Chunk(chunk)) => {
                let key = accept_owner(chunk.owner.as_ref(), &targets)?;
                let collected = partial.entry(key.clone()).or_default();
                if collected.ended || collected.chunks != chunk.sequence {
                    let reason = "分割された結果の順序が正しくない".to_string();
                    outcome.invalid.entry(key).or_insert(reason);
                    continue;
                }
                collected.chunks += 1;
                collected.facts.extend(chunk.facts);
                collected.dependencies.extend(chunk.dependencies);
                collected.lookups.extend(chunk.lookups);
                collected.diagnostics.extend(chunk.diagnostics);
            }
            Some(connector_message::Body::OwnerEnd(end)) => {
                let key = accept_owner(end.owner.as_ref(), &targets)?;
                let collected = partial.entry(key.clone()).or_default();
                let result = if collected.ended {
                    Err("完了の通知が重複している".to_string())
                } else if collected.chunks != end.chunk_count {
                    Err("分割された結果の件数が完了の通知と合わない".to_string())
                } else {
                    collected.coverage = end.coverage;
                    validate(collected, inputs)
                };
                collected.ended = true;
                ended += 1;
                if let Err(reason) = result {
                    outcome.invalid.entry(key).or_insert(reason);
                }
            }
            Some(connector_message::Body::RunEnd(end)) => {
                if end.owner_count != ended {
                    return Err("完了した件数が全体の完了の通知と合わない".into());
                }
                break;
            }
            Some(connector_message::Body::Hello(_)) => return Err("Hello が重複している".into()),
            None => return Err("全体の完了の通知の前に結果が途切れた".into()),
        }
    }
    if next(&receiver, deadline)?.is_some() {
        return Err("全体の完了の通知の後にメッセージがある".into());
    }
    loop {
        match process.0.try_wait().map_err(|e| e.to_string())? {
            Some(status) if status.success() => return Ok(()),
            Some(_) => return Err("接続プログラムが異常終了した".into()),
            None if Instant::now() >= deadline => return Err("時間切れ".into()),
            None => thread::sleep(Duration::from_millis(5)),
        }
    }
}

fn next(receiver: &Incoming, deadline: Instant) -> Result<Option<connector_message::Body>, String> {
    match receiver.recv_timeout(deadline.saturating_duration_since(Instant::now())) {
        Ok(Ok(Some(message))) => message
            .body
            .map(Some)
            .ok_or_else(|| "種類が不明なメッセージがある".into()),
        Ok(Ok(None)) | Err(RecvTimeoutError::Disconnected) => Ok(None),
        Ok(Err(e)) if e.kind() == std::io::ErrorKind::UnexpectedEof => {
            Err("メッセージの途中で結果が途切れた".into())
        }
        Ok(Err(e)) => Err(format!("メッセージを読めない: {e}")),
        Err(RecvTimeoutError::Timeout) => Err("時間切れ".into()),
    }
}

fn accept_owner(owner: Option<&Owner>, targets: &BTreeSet<String>) -> Result<OwnerKey, String> {
    let key = OwnerKey::from_proto(owner).ok_or("結果の単位の指定がない")?;
    match &key {
        OwnerKey::File(path) if !targets.contains(path) => {
            Err(format!("依頼していないファイルの結果がある: {path}"))
        }
        _ => Ok(key),
    }
}

/// 列挙の値が定義にない場合や、根拠が入力と合わない場合は、結果を採用しない。
fn validate(collected: &Collected, inputs: &BTreeMap<String, Input>) -> Result<(), String> {
    let lookups: BTreeSet<_> = collected.lookups.iter().map(|l| l.key.as_str()).collect();
    if lookups.len() != collected.lookups.len() {
        return Err("探索の範囲の key が重複している".into());
    }
    let keys: BTreeSet<_> = collected
        .facts
        .iter()
        .map(|f| f.local_key.as_str())
        .collect();
    if keys.len() != collected.facts.len() {
        return Err("断片の local_key が重複している".into());
    }
    for fact in &collected.facts {
        validate_fact(fact, &lookups, inputs)
            .map_err(|e| format!("断片 {}: {e}", fact.local_key))?;
    }
    for dependency in &collected.dependencies {
        if !keys.contains(dependency.consumer_key.as_str()) {
            return Err(format!(
                "依存関係が指す断片がない: {}",
                dependency.consumer_key
            ));
        }
        if dependency.kind() == DependencyKind::Unspecified {
            return Err("依存関係の種類が不明".into());
        }
    }
    for diagnostic in &collected.diagnostics {
        validate_spans(&diagnostic.spans, inputs)?;
    }
    let mut seen = BTreeSet::new();
    for coverage in &collected.coverage {
        if coverage.capability() == Capability::Unspecified || !seen.insert(coverage.capability) {
            return Err("解析の状態の断片の種類が不明か、重複している".into());
        }
        match coverage.state() {
            CoverageState::Unspecified => return Err("解析の状態が不明".into()),
            CoverageState::MissingDependency if coverage.missing_dependencies.is_empty() => {
                return Err("不足した依存パッケージの名前がない".into());
            }
            _ => {}
        }
    }
    Ok(())
}

fn validate_fact(
    fact: &Fact,
    lookups: &BTreeSet<&str>,
    inputs: &BTreeMap<String, Input>,
) -> Result<(), String> {
    let evidence = fact.evidence.as_ref().ok_or("根拠がない")?;
    if evidence.spans.is_empty() || evidence.rule_name.is_empty() {
        return Err("根拠の位置か規則の名前がない".into());
    }
    validate_spans(&evidence.spans, inputs)?;
    let check = |resolution: Option<&Resolution>| {
        let resolution = resolution.ok_or("値と参照先の状態がない")?;
        let candidates = &resolution.candidates;
        let ok = match resolution.state() {
            ResolutionState::Unspecified => false,
            ResolutionState::Resolved => candidates.len() == 1,
            ResolutionState::Conditional => {
                !candidates.is_empty() && candidates.iter().all(|c| !c.condition.is_empty())
            }
            ResolutionState::Ambiguous => candidates.len() >= 2,
            ResolutionState::Unknown | ResolutionState::Unavailable => {
                !resolution.reason.is_empty()
            }
        };
        if !ok {
            return Err("値と参照先の状態が候補、条件、理由と合わない".to_string());
        }
        if resolution
            .lookup_keys
            .iter()
            .any(|k| !lookups.contains(k.as_str()))
        {
            return Err("参照する探索の範囲がない".into());
        }
        Ok(())
    };
    match fact.payload.as_ref().ok_or("内容がない")? {
        fact::Payload::Declaration(d) => {
            if d.symbol.is_empty() || d.kind() == DeclarationKind::Unspecified {
                return Err("宣言の symbol か種類がない".into());
            }
        }
        fact::Payload::Reference(r) => {
            if r.kind() == ReferenceKind::Unspecified {
                return Err("参照の種類が不明".into());
            }
            check(r.target.as_ref())?;
        }
        fact::Payload::ApiCall(c) => check(c.destination.as_ref())?,
        fact::Payload::ApiEntry(e) => {
            if e.method.is_empty() || !e.path.starts_with('/') {
                return Err("入口の method か path が不正".into());
            }
            for field in &e.fields {
                if field.direction() == FieldDirection::Unspecified {
                    return Err("項目の入出力の区別がない".into());
                }
                check(field.r#type.as_ref())?;
            }
        }
    }
    Ok(())
}

fn validate_spans(spans: &[Span], inputs: &BTreeMap<String, Input>) -> Result<(), String> {
    for span in spans {
        let input = inputs
            .get(&span.path)
            .ok_or_else(|| format!("根拠のファイルが入力にない: {}", span.path))?;
        if input.digest != span.content_digest {
            return Err(format!("根拠のファイルの内容が入力と異なる: {}", span.path));
        }
        if span.start_byte > span.end_byte || span.end_byte > input.len {
            return Err(format!("根拠の位置がファイルの範囲にない: {}", span.path));
        }
    }
    Ok(())
}

pub fn capability_name(value: i32) -> &'static str {
    match Capability::try_from(value) {
        Ok(Capability::Declarations) => "declarations",
        Ok(Capability::References) => "references",
        Ok(Capability::ApiCalls) => "api_calls",
        Ok(Capability::ApiEntries) => "api_entries",
        _ => "unknown",
    }
}
