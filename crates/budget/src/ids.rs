//! New record ids in 0.2.1's shape: a letter for the kind, `_`, then 20 hex digits (`t_3f9a…`). The phone gives a
//! random seed; tests give a fixed one, so their ids repeat.

use sha2::{Digest, Sha256};

/// Where new ids come from.
#[derive(Debug, Clone)]
pub struct Ids {
    seed: [u8; 32],
    counter: u64,
}

impl Ids {
    /// From a seed (random bytes on the phone).
    pub fn new(seed: &[u8]) -> Ids {
        let mut s = [0u8; 32];
        for (d, v) in s.iter_mut().zip(Sha256::digest(seed).iter()) {
            *d = *v;
        }
        Ids {
            seed: s,
            counter: 0,
        }
    }

    /// A new id with its kind's letter: `a` account, `c` category, `t` entry, `p` plan line, `r` bill, `g` goal,
    /// `x` receipt.
    pub fn next(&mut self, prefix: &str) -> String {
        self.counter = self.counter.wrapping_add(1);
        let mut h = Sha256::new();
        h.update(self.seed);
        h.update(self.counter.to_le_bytes());
        let hex: String = h.finalize().iter().map(|b| format!("{b:02x}")).collect();
        format!("{prefix}_{}", hex.get(..20).unwrap_or(""))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ids_have_0_2_1s_shape_and_never_repeat() {
        let mut i = Ids::new(b"seed");
        let a = i.next("t");
        let b = i.next("t");
        assert_ne!(a, b);
        assert_eq!(a.len(), 22);
        assert!(a.starts_with("t_"));
        assert!(a[2..].chars().all(|c| c.is_ascii_hexdigit()));
        assert_eq!(Ids::new(b"seed").next("t"), a);
    }
}
