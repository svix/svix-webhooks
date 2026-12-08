use anyhow::Result;
use rand::distr::SampleString as _;

const BASE62: &[u8; 62] = b"0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz";

pub fn random_base62_string(len: usize) -> Result<String> {
    let chars = (*BASE62).map(char::from);
    let distribution = rand::distr::slice::Choose::new(&chars);
    Ok(distribution?.sample_string(&mut rand::rng(), len))
}

pub fn generate_play_token() -> Result<String> {
    random_base62_string(27)
}

#[cfg(test)]
mod tests {
    use super::generate_play_token;

    #[test]
    fn test_generate_play_token() {
        let out1 = generate_play_token().unwrap();
        let out2 = generate_play_token().unwrap();
        let out3 = generate_play_token().unwrap();

        // Sort of weak as far as assertions go, but this is the least we can expect, right?
        assert_ne!(out1, out2, "random tokens should be different");
        assert_ne!(out2, out3, "random tokens should be different");
        assert_ne!(out3, out1, "random tokens should be different");
    }
}
