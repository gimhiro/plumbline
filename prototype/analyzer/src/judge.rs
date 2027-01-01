//! 呼び出しと入口の対応付けと、CI の判定。

use crate::{
    proto::{connector::v1::*, store::v1::OwnerResult},
    session::{OwnerKey, capability_name},
    store::Results,
};
use serde::Serialize;

pub struct Snapshot {
    pub project: String,
    /// プロジェクト全体に関わる失敗。
    pub failure: Option<String>,
    pub results: Results,
}

#[derive(Serialize, Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
#[serde(rename_all = "snake_case")]
pub enum Verdict {
    /// 通過。
    Pass,
    /// 通過するが、報告と設計書に示す。
    Recorded,
    /// CI を通さない。
    Error,
}

#[derive(Serialize, Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
#[serde(rename_all = "snake_case")]
pub enum Category {
    /// 解析の失敗。途切れた結果を含む。
    AnalysisFailed,
    /// 依存パッケージの不足。
    DependencyMissing,
    /// 未対応の記法、機能、版。
    AnalysisUnsupported,
    /// 設定で明示した対象外。
    Excluded,
    /// 接続先が確定。
    ConnectionResolved,
    /// 接続先が条件ごとに確定。
    ConnectionConditional,
    /// 合う入口がない。
    ConnectionMissing,
    /// 接続先の候補を限定できない、または候補の範囲が確定しない。
    ConnectionUndetermined,
    /// 解析が完了していないため、接続先を判定できない。
    ConnectionUnavailable,
    /// 入力と出力の項目がコードから決まらない。
    FieldUndetermined,
    /// 解析が完了していないため、項目を判定できない。
    FieldUnavailable,
    /// API の呼び出し以外の参照先がコードから決まらない。
    ReferenceUndetermined,
    /// 解析が完了していないため、参照先を判定できない。
    ReferenceUnavailable,
    /// 接続プログラムの診断。
    Diagnostic,
}

#[derive(Serialize, Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Decision {
    pub project: String,
    /// 元のファイルか、`rule:` を付けた規則の名前。プロジェクト全体の場合は空。
    pub owner: String,
    /// 断片の local_key と項目、または断片の種類。
    pub subject: String,
    pub verdict: Verdict,
    pub category: Category,
    pub reason: String,
    /// 影響範囲、候補、接続先。
    pub related: Vec<String>,
    /// `ファイル:開始-終了` (バイト位置)。
    pub evidence: Vec<String>,
}

#[derive(Serialize, Debug, Clone, PartialEq, Eq)]
pub struct Report {
    pub revision: String,
    pub environment: String,
    pub verdict: Verdict,
    pub decisions: Vec<Decision>,
}

/// 依頼したすべての範囲の解析が完了したか。
pub fn is_complete(snapshot: &Snapshot) -> bool {
    let complete = |r: &OwnerResult| {
        r.coverage
            .iter()
            .all(|c| c.state() == CoverageState::Complete)
    };
    snapshot.failure.is_none() && snapshot.results.values().all(complete)
}

struct Entry<'a> {
    label: String,
    service: &'a str,
    method: &'a str,
    path: &'a str,
    priority: i32,
}

pub fn judge(revision: &str, environment: &str, snapshots: &[Snapshot]) -> Report {
    let mut entries = Vec::new();
    for snapshot in snapshots {
        for (owner, result) in &snapshot.results {
            for fact in &result.facts {
                if let Some(fact::Payload::ApiEntry(e)) = &fact.payload {
                    entries.push(Entry {
                        label: format!("{}:{}#{}", snapshot.project, owner.label(), fact.local_key),
                        service: &e.service,
                        method: &e.method,
                        path: &e.path,
                        priority: e.priority,
                    });
                }
            }
        }
    }
    let all_entries_known = snapshots.iter().all(|s| {
        let known = |c: &Coverage| {
            c.capability() != Capability::ApiEntries || c.state() == CoverageState::Complete
        };
        s.failure.is_none() && s.results.values().all(|r| r.coverage.iter().all(known))
    });

    let mut decisions = Vec::new();
    for snapshot in snapshots {
        if let Some(failure) = &snapshot.failure {
            decisions.push(Decision {
                project: snapshot.project.clone(),
                owner: String::new(),
                subject: String::new(),
                verdict: Verdict::Error,
                category: Category::AnalysisFailed,
                reason: failure.clone(),
                related: Vec::new(),
                evidence: Vec::new(),
            });
        }
        for (owner, result) in &snapshot.results {
            let judge = OwnerJudge {
                project: &snapshot.project,
                owner,
                result,
            };
            judge.analysis(&mut decisions);
            judge.facts(&entries, all_entries_known, &mut decisions);
        }
    }
    decisions.sort();
    let error = decisions.iter().any(|d| d.verdict == Verdict::Error);
    Report {
        revision: revision.to_string(),
        environment: environment.to_string(),
        verdict: if error { Verdict::Error } else { Verdict::Pass },
        decisions,
    }
}

struct OwnerJudge<'a> {
    project: &'a str,
    owner: &'a OwnerKey,
    result: &'a OwnerResult,
}

/// 判定、分類、理由、関係する対象。
type Judgement = (Verdict, Category, String, Vec<String>);

impl OwnerJudge<'_> {
    fn decision(&self, subject: &str, judgement: Judgement, spans: &[Span]) -> Decision {
        let (verdict, category, reason, related) = judgement;
        Decision {
            project: self.project.to_string(),
            owner: self.owner.label(),
            subject: subject.to_string(),
            verdict,
            category,
            reason,
            related,
            evidence: spans
                .iter()
                .map(|s| format!("{}:{}-{}", s.path, s.start_byte, s.end_byte))
                .collect(),
        }
    }

    fn analysis(&self, decisions: &mut Vec<Decision>) {
        if self.result.excluded {
            let reason = "設定で対象外とした".to_string();
            let judgement = (Verdict::Recorded, Category::Excluded, reason, Vec::new());
            decisions.push(self.decision("", judgement, &[]));
        }
        for coverage in &self.result.coverage {
            let category = match coverage.state() {
                CoverageState::Complete => continue,
                CoverageState::MissingDependency => Category::DependencyMissing,
                CoverageState::Unsupported => Category::AnalysisUnsupported,
                CoverageState::Failed | CoverageState::Unspecified => Category::AnalysisFailed,
            };
            let mut related = coverage.affected_scopes.clone();
            related.extend(
                coverage
                    .missing_dependencies
                    .iter()
                    .map(|d| format!("package:{d}")),
            );
            let judgement = (Verdict::Error, category, coverage.cause.clone(), related);
            decisions.push(self.decision(capability_name(coverage.capability), judgement, &[]));
        }
        // 診断だけでは CI を止めない。止めるかどうかは解析の状態から決める。
        for diagnostic in &self.result.diagnostics {
            let judgement = (
                Verdict::Recorded,
                Category::Diagnostic,
                diagnostic.cause.clone(),
                diagnostic.affected_scopes.clone(),
            );
            decisions.push(self.decision(&diagnostic.code, judgement, &diagnostic.spans));
        }
    }

    fn facts(&self, entries: &[Entry], all_known: bool, decisions: &mut Vec<Decision>) {
        for fact in &self.result.facts {
            let spans = fact.evidence.as_ref().map_or(&[][..], |e| &e.spans);
            match &fact.payload {
                Some(fact::Payload::ApiCall(call)) => {
                    let judgement = self.connection(call, entries, all_known);
                    decisions.push(self.decision(&fact.local_key, judgement, spans));
                }
                Some(fact::Payload::ApiEntry(entry)) => {
                    for field in &entry.fields {
                        let categories = (Category::FieldUndetermined, Category::FieldUnavailable);
                        if let Some(j) = undetermined(field.r#type.as_ref(), categories) {
                            let direction = match field.direction() {
                                FieldDirection::Input => "input",
                                _ => "output",
                            };
                            let subject = format!("{} {direction} {}", fact.local_key, field.path);
                            decisions.push(self.decision(&subject, j, spans));
                        }
                    }
                }
                Some(fact::Payload::Reference(reference)) => {
                    let categories = (
                        Category::ReferenceUndetermined,
                        Category::ReferenceUnavailable,
                    );
                    if let Some(j) = undetermined(reference.target.as_ref(), categories) {
                        decisions.push(self.decision(&fact.local_key, j, spans));
                    }
                }
                Some(fact::Payload::Declaration(_)) | None => {}
            }
        }
    }

    fn connection(&self, call: &ApiCall, entries: &[Entry], all_known: bool) -> Judgement {
        let empty = Resolution::default();
        let destination = call.destination.as_ref().unwrap_or(&empty);
        let values = || {
            destination
                .candidates
                .iter()
                .map(|c| c.value.clone())
                .collect()
        };
        let error = |category, reason: &str, related| {
            (Verdict::Error, category, reason.to_string(), related)
        };
        match destination.state() {
            ResolutionState::Resolved | ResolutionState::Conditional => {}
            ResolutionState::Ambiguous => {
                return error(
                    Category::ConnectionUndetermined,
                    "接続先の候補を限定できない",
                    values(),
                );
            }
            ResolutionState::Unknown => {
                return error(
                    Category::ConnectionUndetermined,
                    &destination.reason,
                    values(),
                );
            }
            ResolutionState::Unavailable | ResolutionState::Unspecified => {
                return error(
                    Category::ConnectionUnavailable,
                    &destination.reason,
                    values(),
                );
            }
        }
        let open = self
            .result
            .lookups
            .iter()
            .any(|l| !l.complete && destination.lookup_keys.contains(&l.key));
        if open {
            return error(
                Category::ConnectionUndetermined,
                "接続先の候補を探す範囲が確定しない",
                values(),
            );
        }
        let mut connected = Vec::new();
        for candidate in &destination.candidates {
            let found = matching(&call.service, &candidate.value, entries);
            match found.as_slice() {
                [entry] if candidate.condition.is_empty() => connected.push(entry.label.clone()),
                [entry] => connected.push(format!("{} => {}", candidate.condition, entry.label)),
                [] if all_known => {
                    return error(
                        Category::ConnectionMissing,
                        "合う API の入口がない",
                        vec![candidate.value.clone()],
                    );
                }
                [] => {
                    return error(
                        Category::ConnectionUnavailable,
                        "API の入口の解析が完了していないため、接続先を判定できない",
                        vec![candidate.value.clone()],
                    );
                }
                several => {
                    return error(
                        Category::ConnectionUndetermined,
                        "同じ優先順位の API の入口が複数ある",
                        several.iter().map(|e| e.label.clone()).collect(),
                    );
                }
            }
        }
        let category = if destination.state() == ResolutionState::Conditional {
            Category::ConnectionConditional
        } else {
            Category::ConnectionResolved
        };
        (Verdict::Pass, category, String::new(), connected)
    }
}

/// 決まらない項目と参照先は示して通し、解析の未完了で判定できないものはエラーにする。
fn undetermined(
    resolution: Option<&Resolution>,
    (unknown, unavailable): (Category, Category),
) -> Option<Judgement> {
    let resolution = resolution?;
    let values = resolution
        .candidates
        .iter()
        .map(|c| c.value.clone())
        .collect();
    match resolution.state() {
        ResolutionState::Resolved | ResolutionState::Conditional => None,
        ResolutionState::Ambiguous | ResolutionState::Unknown => {
            let reason = match resolution.reason.as_str() {
                "" => "コードからは決まらない".to_string(),
                reason => format!("コードからは決まらない: {reason}"),
            };
            Some((Verdict::Recorded, unknown, reason, values))
        }
        ResolutionState::Unavailable | ResolutionState::Unspecified => Some((
            Verdict::Error,
            unavailable,
            resolution.reason.clone(),
            values,
        )),
    }
}

/// 合う入口のうち、優先順位が最も高いものを返す。
fn matching<'a, 'b>(
    service: &str,
    destination: &str,
    entries: &'b [Entry<'a>],
) -> Vec<&'b Entry<'a>> {
    let Some((method, path)) = destination.split_once(' ') else {
        return Vec::new();
    };
    let mut found: Vec<_> = entries
        .iter()
        .filter(|e| e.service == service && e.method == method && path_matches(path, e.path))
        .collect();
    let best = found.iter().map(|e| e.priority).min();
    found.retain(|e| Some(e.priority) == best);
    found
}

/// 呼び出し側の引数は、入口の引数だけに対応させる。引数の値が入口の固定の文字列と
/// 同じになる場合は扱わない。
fn path_matches(call: &str, entry: &str) -> bool {
    let is_parameter = |s: &str| s.starts_with('{') && s.ends_with('}');
    let (call, entry): (Vec<_>, Vec<_>) = (call.split('/').collect(), entry.split('/').collect());
    call.len() == entry.len()
        && call
            .iter()
            .zip(&entry)
            .all(|(c, e)| is_parameter(e) && !c.is_empty() || c == e)
}
