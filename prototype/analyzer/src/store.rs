//! 結果の保存。1 つの単位 (原則として元のファイル) を 1 つのファイルに保存する。
//!
//! `<store>/<環境>/latest/<プロジェクト>/` に今回の結果、`baseline` に最後に完了した結果を置く。

use crate::{digest, proto::store::v1::OwnerResult, session::OwnerKey};
use prost::Message;
use std::{
    collections::BTreeMap,
    fs, io,
    path::{Path, PathBuf},
};

pub type Results = BTreeMap<OwnerKey, OwnerResult>;

#[derive(Debug, Default, PartialEq, Eq)]
pub struct Changes {
    pub written: usize,
    pub unchanged: usize,
    pub removed: usize,
}

pub struct Store {
    root: PathBuf,
}

impl Store {
    pub fn new(root: &Path, environment: &str) -> Self {
        Self {
            root: root.join(environment),
        }
    }

    fn dir(&self, area: &str, project: &str) -> PathBuf {
        self.root.join(area).join(project)
    }

    pub fn load(&self, area: &str, project: &str) -> io::Result<Results> {
        let mut results = Results::new();
        for path in files(&self.dir(area, project))? {
            let result = OwnerResult::decode(fs::read(&path)?.as_slice())
                .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;
            let key = OwnerKey::from_proto(result.owner.as_ref())
                .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, "結果の単位がない"))?;
            results.insert(key, result);
        }
        Ok(results)
    }

    /// 内容が変わった単位だけを差し替え、なくなった単位を取り除く。
    pub fn replace(&self, area: &str, project: &str, results: &Results) -> io::Result<Changes> {
        let dir = self.dir(area, project);
        fs::create_dir_all(&dir)?;
        let mut changes = Changes::default();
        let mut keep = std::collections::HashSet::new();
        for (key, result) in results {
            let path = dir.join(format!("{}.pb", digest(format!("{key:?}").as_bytes())));
            let bytes = result.encode_to_vec();
            if fs::read(&path).is_ok_and(|old| old == bytes) {
                changes.unchanged += 1;
            } else {
                // 書き込みの途中で止まっても、前の結果を壊さない。
                let temporary = path.with_extension("tmp");
                fs::write(&temporary, bytes)?;
                fs::rename(&temporary, &path)?;
                changes.written += 1;
            }
            keep.insert(path);
        }
        for path in files(&dir)? {
            if !keep.contains(&path) {
                fs::remove_file(path)?;
                changes.removed += 1;
            }
        }
        Ok(changes)
    }
}

fn files(dir: &Path) -> io::Result<Vec<PathBuf>> {
    let entries = match fs::read_dir(dir) {
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
        other => other?,
    };
    let mut paths = entries
        .map(|e| Ok(e?.path()))
        .collect::<io::Result<Vec<_>>>()?;
    paths.retain(|p| p.extension().is_some_and(|e| e == "pb"));
    Ok(paths)
}
