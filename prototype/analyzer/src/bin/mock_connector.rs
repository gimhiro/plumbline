//! 決まった断片を返す模擬の接続プログラム。引数の名前で、失敗や決まらない箇所を再現する。
//!
//! ファイル名に `api` を含むファイルは入口を、`call` を含むファイルは呼び出しを返す。
//! すべてのファイルは、先頭の行を名前とする宣言を返す。

use analyzer_core::{frame, proto::connector::v1::*};
use connector_message::Body;
use std::io::{self, Write};

fn main() -> io::Result<()> {
    let scenario = std::env::args().nth(1).unwrap_or_else(|| "ok".into());
    let scenario = scenario.as_str();
    let mut capabilities = vec![
        Capability::Declarations.into(),
        Capability::References.into(),
        Capability::ApiCalls.into(),
        Capability::ApiEntries.into(),
    ];
    if scenario == "no-capability" {
        capabilities.pop();
    }
    send(Body::Hello(Hello {
        protocol_version: if scenario == "old-protocol" { 99 } else { 1 },
        connector_name: "mock".into(),
        connector_version: "1".into(),
        analyzers: vec![],
        capabilities,
    }))?;
    let Some(request) = frame::read::<AnalyzeRequest>(&mut io::stdin().lock())? else {
        return Ok(());
    };
    if scenario == "hang" {
        std::thread::sleep(std::time::Duration::from_secs(60));
    }
    let project = request.project.clone().unwrap_or_default();
    let mut targets = request.target_files.clone();
    if scenario == "reordered" {
        targets.reverse();
    }
    for (index, path) in targets.iter().enumerate() {
        let digest = &project
            .files
            .iter()
            .find(|f| &f.path == path)
            .unwrap()
            .content_digest;
        let text = std::fs::read_to_string(format!("{}/{path}", project.root))?;
        let mut chunks = result(scenario, path, digest, &text);
        if scenario == "reordered" {
            chunks.reverse();
        }
        let owner = Some(Owner {
            kind: Some(owner::Kind::File(path.clone())),
        });
        let count = chunks.len() as u32;
        for (sequence, mut chunk) in chunks.into_iter().enumerate() {
            chunk.owner = owner.clone();
            chunk.sequence =
                sequence as u32 + u32::from(scenario == "bad-sequence" && sequence > 0);
            send(Body::Chunk(chunk))?;
        }
        if index + 1 == targets.len() {
            match scenario {
                "truncated" => return Ok(()),
                "cut-message" => {
                    // 100 バイトと宣言し、2 バイトだけを送る。
                    io::stdout().write_all(&[100, 1, 2])?;
                    return Ok(());
                }
                _ => {}
            }
        }
        send(Body::OwnerEnd(OwnerEnd {
            owner,
            chunk_count: count,
            coverage: coverage(scenario, path, &request.required_capabilities),
        }))?;
    }
    if scenario == "no-run-end" {
        return Ok(());
    }
    send(Body::RunEnd(RunEnd {
        owner_count: targets.len() as u32,
    }))?;
    if scenario == "crash" {
        std::process::exit(3);
    }
    Ok(())
}

fn send(body: Body) -> io::Result<()> {
    let mut out = io::stdout().lock();
    frame::write(&mut out, &ConnectorMessage { body: Some(body) })?;
    out.flush()
}

fn coverage(scenario: &str, path: &str, required: &[i32]) -> Vec<Coverage> {
    let state = |capability: i32| {
        let api_entries = capability == i32::from(Capability::ApiEntries);
        match scenario {
            "parse-failure" if path.contains("api") => CoverageState::Failed,
            "missing-dependency" if path.contains("api") && api_entries => {
                CoverageState::MissingDependency
            }
            "unsupported" if path.contains("api") && api_entries => CoverageState::Unsupported,
            _ => CoverageState::Complete,
        }
    };
    let mut list: Vec<_> = required
        .iter()
        .map(|&capability| {
            let state = state(capability);
            let incomplete = state != CoverageState::Complete;
            let missing = state == CoverageState::MissingDependency;
            Coverage {
                capability,
                state: state.into(),
                cause: if incomplete {
                    scenario.to_string()
                } else {
                    String::new()
                },
                missing_dependencies: if missing {
                    vec!["web-framework".into()]
                } else {
                    vec![]
                },
                affected_scopes: if incomplete {
                    vec![path.to_string()]
                } else {
                    vec![]
                },
            }
        })
        .collect();
    if scenario == "no-coverage" {
        list.pop();
    }
    list
}

fn resolution(state: ResolutionState, candidates: &[(&str, &str)], reason: &str) -> Resolution {
    Resolution {
        state: state.into(),
        candidates: candidates
            .iter()
            .map(|(value, condition)| Candidate {
                value: value.to_string(),
                condition: condition.to_string(),
            })
            .collect(),
        reason: reason.into(),
        lookup_keys: vec![],
    }
}

fn result(scenario: &str, path: &str, digest: &str, text: &str) -> Vec<ResultChunk> {
    use ResolutionState::*;
    let name = text.lines().next().unwrap_or_default().to_string();
    let fact = |local_key: &str, payload| Fact {
        local_key: local_key.into(),
        evidence: Some(Evidence {
            spans: vec![Span {
                path: path.into(),
                content_digest: if scenario == "wrong-digest" {
                    "0".into()
                } else {
                    digest.into()
                },
                start_byte: 0,
                end_byte: name.len() as u64,
            }],
            rule_name: "mock".into(),
            rule_version: "1".into(),
            derived_from: vec![],
        }),
        payload: Some(payload),
    };
    let mut first = ResultChunk {
        facts: vec![fact(
            "declaration",
            fact::Payload::Declaration(Declaration {
                symbol: format!("{path}#{name}"),
                name: name.clone(),
                kind: DeclarationKind::Function.into(),
            }),
        )],
        ..Default::default()
    };
    if scenario == "parse-failure" && path.contains("api") {
        first.facts.clear();
        first.diagnostics.push(Diagnostic {
            code: "syntax-error".into(),
            cause: "構文の誤り".into(),
            affected_scopes: vec![path.into()],
            spans: vec![],
        });
        return vec![first];
    }
    let mut chunks = vec![first];
    let hides_entry = matches!(scenario, "missing-dependency" | "unsupported" | "no-entry");
    if path.contains("api") && !hides_entry {
        let field = |direction: FieldDirection, path: &str, r#type| Field {
            direction: direction.into(),
            path: path.into(),
            r#type: Some(r#type),
        };
        let note = match scenario {
            "unknown-field" => resolution(Unknown, &[], "代入元の型が決まらない"),
            "unavailable-field" => resolution(Unavailable, &[], "型の解析が完了していない"),
            _ => resolution(Resolved, &[("string", "")], ""),
        };
        let entry = |path: &str, priority| {
            fact::Payload::ApiEntry(ApiEntry {
                service: "items".into(),
                method: "GET".into(),
                path: path.into(),
                handler_symbol: name.clone(),
                fields: vec![
                    field(
                        FieldDirection::Input,
                        "id",
                        resolution(Resolved, &[("int", "")], ""),
                    ),
                    field(FieldDirection::Output, "note", note.clone()),
                ],
                priority,
            })
        };
        let second = if scenario == "same-priority" { 0 } else { 1 };
        chunks.push(ResultChunk {
            facts: vec![
                fact("entry-latest", entry("/items/latest", 0)),
                fact("entry-item", entry("/items/{id}", second)),
            ],
            ..Default::default()
        });
    }
    if path.contains("call") {
        let item = ("GET /items/{x}", "");
        let mut destination = match scenario {
            "conditional" => resolution(
                Conditional,
                &[
                    ("GET /items/{x}", "id がある"),
                    ("GET /items/latest", "id がない"),
                ],
                "",
            ),
            "ambiguous" => resolution(Ambiguous, &[item, ("GET /items/latest", "")], ""),
            "unknown-destination" => resolution(Unknown, &[], "URL が実行時の値だけで決まる"),
            "unavailable-destination" => {
                resolution(Unavailable, &[], "対象外のコードにある URL を取得できない")
            }
            "literal-destination" | "same-priority" => {
                resolution(Resolved, &[("GET /items/latest", "")], "")
            }
            "invalid-resolution" => resolution(Resolved, &[], ""),
            _ => resolution(Resolved, &[item], ""),
        };
        destination.lookup_keys = vec!["url".into()];
        let target = match scenario {
            "unknown-reference" => resolution(Unknown, &[], "受け取る値の型が決まらない"),
            _ => resolution(Resolved, &[("request", "")], ""),
        };
        chunks.push(ResultChunk {
            facts: vec![
                fact(
                    "reference",
                    fact::Payload::Reference(Reference {
                        kind: ReferenceKind::Invoke.into(),
                        from_symbol: name.clone(),
                        target: Some(target),
                    }),
                ),
                fact(
                    "call",
                    fact::Payload::ApiCall(ApiCall {
                        from_symbol: name.clone(),
                        service: "items".into(),
                        destination: Some(destination),
                    }),
                ),
            ],
            dependencies: vec![Dependency {
                consumer_key: "call".into(),
                provider: "request".into(),
                kind: DependencyKind::Declaration.into(),
                observed_digest: String::new(),
            }],
            lookups: vec![Lookup {
                key: "url".into(),
                scope: path.into(),
                query: "request の第 1 引数".into(),
                candidates: vec![item.0.into()],
                complete: scenario != "open-lookup",
            }],
            ..Default::default()
        });
    }
    chunks
}
