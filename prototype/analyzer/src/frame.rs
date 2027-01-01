//! バイト数を varint で前に付けたメッセージの読み書き。

use prost::Message;
use std::io::{self, Read, Write};

/// 壊れた長さを読んだときに、大量のメモリを確保しないための上限。
pub const MAX_FRAME: u64 = 64 * 1024 * 1024;

pub fn write<M: Message>(out: &mut impl Write, message: &M) -> io::Result<()> {
    out.write_all(&message.encode_length_delimited_to_vec())
}

/// メッセージの境目で終わった場合は `None`、途中で終わった場合はエラーを返す。
pub fn read<M: Message + Default>(input: &mut impl Read) -> io::Result<Option<M>> {
    let mut len = 0u64;
    let mut shift = 0;
    loop {
        let mut byte = [0u8];
        match input.read_exact(&mut byte) {
            Ok(()) => {}
            Err(e) if e.kind() == io::ErrorKind::UnexpectedEof && shift == 0 => return Ok(None),
            Err(e) => return Err(e),
        }
        len |= u64::from(byte[0] & 0x7f) << shift;
        if byte[0] & 0x80 == 0 {
            break;
        }
        shift += 7;
        if shift > 28 {
            return Err(invalid("メッセージの長さが不正"));
        }
    }
    if len > MAX_FRAME {
        return Err(invalid("メッセージが上限より大きい"));
    }
    let mut body = vec![0; len as usize];
    input.read_exact(&mut body)?;
    M::decode(body.as_slice())
        .map(Some)
        .map_err(|e| invalid(&e.to_string()))
}

fn invalid(message: &str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, message.to_string())
}
