//! 接続プログラムに解析を依頼し、結果を保存し、CI の判定を出す基幹部分の試作。

pub mod config;
pub mod frame;
pub mod judge;
pub mod run;
pub mod session;
pub mod store;

/// Protobuf の定義から作ったコード。
pub mod proto {
    pub mod connector {
        pub mod v1 {
            include!(concat!(env!("OUT_DIR"), "/plumbline.connector.v1.rs"));
        }
    }
    pub mod store {
        pub mod v1 {
            include!(concat!(env!("OUT_DIR"), "/plumbline.store.v1.rs"));
        }
    }
}

pub const PROTOCOL_VERSION: u32 = 1;

pub fn digest(bytes: &[u8]) -> String {
    use sha2::{Digest, Sha256};
    Sha256::digest(bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}
