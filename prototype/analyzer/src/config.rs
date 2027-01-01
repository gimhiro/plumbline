//! 解析の設定。パスは設定ファイルの場所からの相対で書く。

use crate::{digest, proto::connector::v1::*};
use serde::Deserialize;
use std::{
    collections::BTreeMap,
    fs, io,
    path::{Path, PathBuf},
};

#[derive(Deserialize, Clone)]
#[serde(deny_unknown_fields)]
pub struct Config {
    pub revision: String,
    /// 環境の名前と、その設定値。
    pub environments: BTreeMap<String, BTreeMap<String, String>>,
    pub projects: Vec<ProjectConfig>,
}

#[derive(Deserialize, Clone)]
#[serde(deny_unknown_fields)]
pub struct ProjectConfig {
    pub key: String,
    pub language: String,
    pub root: PathBuf,
    /// 設定ファイルの場所。接続プログラムをここで起動する。
    #[serde(skip)]
    pub base: PathBuf,
    /// 接続プログラムの起動のコマンドと引数。
    pub connector: Vec<String>,
    /// root からの相対のディレクトリかファイル。
    pub sources: Vec<String>,
    pub extensions: Vec<String>,
    #[serde(default)]
    pub config_files: Vec<String>,
    #[serde(default)]
    pub exclude: Vec<String>,
    /// declarations、references、api_calls、api_entries。
    pub capabilities: Vec<String>,
    #[serde(default)]
    pub rules: BTreeMap<String, String>,
    #[serde(default)]
    pub options: serde_json::Value,
    #[serde(default = "default_timeout")]
    pub timeout_seconds: u64,
}

fn default_timeout() -> u64 {
    600
}

/// 読み込んだ入力ファイル。
#[derive(Clone)]
pub struct Input {
    pub digest: String,
    pub len: u64,
    pub role: InputRole,
}

#[derive(Default)]
pub struct Inputs {
    pub files: BTreeMap<String, Input>,
    pub excluded: BTreeMap<String, Input>,
}

impl Config {
    pub fn load(path: &Path) -> Result<Self, String> {
        let text = fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
        let mut config: Config =
            serde_json::from_str(&text).map_err(|e| format!("{}: {e}", path.display()))?;
        let base = std::path::absolute(path).map_err(|e| e.to_string())?;
        let base = base.parent().unwrap_or(Path::new("."));
        let mut keys = std::collections::BTreeSet::new();
        for name in config.environments.keys() {
            check_name(name)?;
        }
        for project in &mut config.projects {
            check_name(&project.key)?;
            if !keys.insert(project.key.clone()) {
                return Err(format!("プロジェクトの名前が重複している: {}", project.key));
            }
            if project.connector.is_empty() {
                return Err(format!("接続プログラムの指定がない: {}", project.key));
            }
            project.capabilities()?;
            project.root = base.join(&project.root);
            project.base = base.to_path_buf();
        }
        Ok(config)
    }
}

/// 保存先のディレクトリの名前に使うため、文字を制限する。
fn check_name(name: &str) -> Result<(), String> {
    let ok = !name.is_empty()
        && name
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_');
    ok.then_some(())
        .ok_or_else(|| format!("名前に使えるのは英数字、-、_ だけ: {name}"))
}

impl ProjectConfig {
    pub fn capabilities(&self) -> Result<Vec<Capability>, String> {
        let mut list = self
            .capabilities
            .iter()
            .map(|name| match name.as_str() {
                "declarations" => Ok(Capability::Declarations),
                "references" => Ok(Capability::References),
                "api_calls" => Ok(Capability::ApiCalls),
                "api_entries" => Ok(Capability::ApiEntries),
                other => Err(format!("断片の種類が不明: {other}")),
            })
            .collect::<Result<Vec<_>, _>>()?;
        list.sort();
        list.dedup();
        Ok(list)
    }

    pub fn inputs(&self) -> io::Result<Inputs> {
        let mut inputs = Inputs::default();
        for source in &self.sources {
            self.walk(source, &mut inputs)?;
        }
        for path in &self.config_files {
            inputs
                .files
                .insert(path.clone(), self.read(path, InputRole::Config)?);
        }
        Ok(inputs)
    }

    fn walk(&self, relative: &str, inputs: &mut Inputs) -> io::Result<()> {
        let full = self.root.join(relative);
        if fs::metadata(&full)
            .map_err(|e| io::Error::new(e.kind(), format!("{}: {e}", full.display())))?
            .is_dir()
        {
            for entry in fs::read_dir(&full)? {
                let name = entry?.file_name();
                let name = name.to_str().ok_or_else(|| {
                    io::Error::new(io::ErrorKind::InvalidData, "UTF-8 でないファイル名がある")
                })?;
                let child = if relative == "." {
                    name.to_string()
                } else {
                    format!("{}/{name}", relative.trim_end_matches('/'))
                };
                self.walk(&child, inputs)?;
            }
            return Ok(());
        }
        let extension = relative.rsplit_once('.').map_or("", |(_, e)| e);
        if self.extensions.iter().any(|e| e == extension) {
            let input = self.read(relative, InputRole::Source)?;
            let files = if self.is_excluded(relative) {
                &mut inputs.excluded
            } else {
                &mut inputs.files
            };
            files.insert(relative.to_string(), input);
        }
        Ok(())
    }

    fn is_excluded(&self, path: &str) -> bool {
        self.exclude.iter().any(|e| {
            let e = e.trim_end_matches('/');
            path == e
                || path
                    .strip_prefix(e)
                    .is_some_and(|rest| rest.starts_with('/'))
        })
    }

    fn read(&self, path: &str, role: InputRole) -> io::Result<Input> {
        let full = self.root.join(path);
        let bytes = fs::read(&full)
            .map_err(|e| io::Error::new(e.kind(), format!("{}: {e}", full.display())))?;
        Ok(Input {
            digest: digest(&bytes),
            len: bytes.len() as u64,
            role,
        })
    }
}
