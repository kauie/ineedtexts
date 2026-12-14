use sha2::{Digest, Sha256};
use std::{fs, path::Path};
pub const BASE: [(&str, &str); 4] = [
    (
        "encoder.int8.onnx",
        "0f35509ddeb9b39002fb077d979a9fe74f06eb0bc4dd5c34f512f82e5111d657",
    ),
    (
        "decoder.int8.onnx",
        "f7c331c5504c2e593c76ed22b728e3f554af6c4a383dde862e719ced08b1da19",
    ),
    (
        "joiner.int8.onnx",
        "bf7dff69e9f2cdbe9943d70da358f38b361c115ba0105bae7e908e0d6ec782f6",
    ),
    (
        "tokens.txt",
        "450e56bd2f036fe5b6aa821865838cc5aa9d8b0106134ce9a9ba0664abe6cd10",
    ),
];
pub fn valid(p: &Path, hash: &str) -> bool {
    let Ok(mut f) = fs::File::open(p) else {
        return false;
    };
    let mut h = Sha256::new();
    std::io::copy(&mut f, &mut h).is_ok() && format!("{:x}", h.finalize()) == hash
}
pub fn ready() -> bool {
    BASE.iter()
        .all(|(n, h)| valid(&Path::new("english").join(n), h))
}
pub const LARGE: [(&str, &str); 4] = [
    (
        "encoder.int8.onnx",
        "92a10bd9c23936ea0566c29f963bc57c2a5df4261b6a8921c39abea66557ca8b",
    ),
    (
        "decoder.int8.onnx",
        "4d097bae3bac5c96018d5293ba39f1b657296102b142affda40378f38b020f41",
    ),
    (
        "joiner.int8.onnx",
        "77a29f3e5ac7d37074e0af465391b80f314015d5b97f0f90c6c7767f1d56f428",
    ),
    (
        "tokens.txt",
        "ec182b70dd42113aff6c5372c75cac58c952443eb22322f57bbd7f53977d497d",
    ),
];

pub fn verified(dir: &Path) -> bool {
    LARGE.iter().all(|(n, h)| valid(&dir.join(n), h))
}
pub fn parakeet_ready() -> bool {
    verified(Path::new("parakeet"))
}
pub fn large_present() -> bool {
    LARGE
        .iter()
        .all(|(n, _)| Path::new("parakeet").join(n).is_file())
}
