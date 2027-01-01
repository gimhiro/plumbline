//! Protobuf の定義から Rust のコードを作る。`protox` が定義を読むため、`protoc` の導入は要らない。
fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("cargo:rerun-if-changed=proto");
    let files = protox::compile(["connector.proto", "store.proto"], ["proto"])?;
    prost_build::compile_fds(files)?;
    Ok(())
}
