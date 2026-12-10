//! Gerador pseudoaleatório determinístico (xorshift64).
//!
//! O núcleo Raft não pode depender de aleatoriedade externa: dado o mesmo
//! `seed`, a sequência de números é sempre a mesma, o que torna os testes
//! de simulação reproduzíveis.

#[derive(Debug, Clone)]
pub struct Rng {
    state: u64,
}

impl Rng {
    /// Cria o gerador. Semente 0 é trocada por uma constante, pois o
    /// xorshift travaria em 0.
    pub fn new(seed: u64) -> Rng {
        let state = if seed == 0 {
            0x9E37_79B9_7F4A_7C15
        } else {
            seed
        };
        Rng { state }
    }

    /// Próximo número de 64 bits.
    pub fn next_u64(&mut self) -> u64 {
        let mut x = self.state;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.state = x;
        x
    }

    /// Número uniforme (aproximado) em `[lo, hi]`, ambos inclusos.
    /// Pré-condição: `lo <= hi`.
    pub fn range_inclusive(&mut self, lo: u64, hi: u64) -> u64 {
        debug_assert!(lo <= hi);
        lo + self.next_u64() % (hi - lo + 1)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mesma_semente_gera_mesma_sequencia() {
        let mut a = Rng::new(42);
        let mut b = Rng::new(42);
        for _ in 0..100 {
            assert_eq!(a.next_u64(), b.next_u64());
        }
    }

    #[test]
    fn sementes_diferentes_divergem() {
        let mut a = Rng::new(1);
        let mut b = Rng::new(2);
        assert_ne!(a.next_u64(), b.next_u64());
    }

    #[test]
    fn range_respeita_limites() {
        let mut r = Rng::new(7);
        for _ in 0..1000 {
            let v = r.range_inclusive(10, 20);
            assert!((10..=20).contains(&v));
        }
    }

    #[test]
    fn semente_zero_nao_trava() {
        let mut r = Rng::new(0);
        assert_ne!(r.next_u64(), 0);
    }
}
