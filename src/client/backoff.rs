
use rand::{Rng, RngExt, rng};
use std::time::Duration;

#[allow(missing_copy_implementations)]
#[derive(Debug, Clone)]
pub struct BackoffConfig {
    
    pub init_backoff: Duration,
    
    pub max_backoff: Duration,
    
    pub base: f64,
}

impl Default for BackoffConfig {
    fn default() -> Self { panic!("STUB: not implemented") }
}

pub(crate) struct Backoff {
    init_backoff: f64,
    next_backoff_secs: f64,
    max_backoff_secs: f64,
    base: f64,
    rng: Option<Box<dyn Rng + Sync + Send>>,
}

impl std::fmt::Debug for Backoff {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { panic!("STUB: not implemented") }
}

impl Backoff {
    
    pub(crate) fn new(config: &BackoffConfig) -> Self { panic!("STUB: not implemented") }

    pub(crate) fn new_with_rng(
        config: &BackoffConfig,
        rng: Option<Box<dyn Rng + Sync + Send>>,
    ) -> Self { panic!("STUB: not implemented") }

    pub(crate) fn next(&mut self) -> Duration { panic!("STUB: not implemented") }
}

#[cfg(test)]
mod tests {
    use std::convert::Infallible;

    use rand::{TryRng, rand_core::utils::fill_bytes_via_next_word};

    use super::*;

    struct FixedRng(u64);

    impl TryRng for FixedRng {
        type Error = Infallible;

        fn try_next_u32(&mut self) -> Result<u32, Self::Error> {
            Ok(self.0 as _)
        }

        fn try_next_u64(&mut self) -> Result<u64, Self::Error> {
            Ok(self.0)
        }

        fn try_fill_bytes(&mut self, dst: &mut [u8]) -> Result<(), Self::Error> {
            fill_bytes_via_next_word(dst, || self.try_next_u64())
        }
    }

    #[test]
    fn test_backoff() {
        let init_backoff_secs = 1.;
        let max_backoff_secs = 500.;
        let base = 3.;

        let config = BackoffConfig {
            init_backoff: Duration::from_secs_f64(init_backoff_secs),
            max_backoff: Duration::from_secs_f64(max_backoff_secs),
            base,
        };

        let assert_fuzzy_eq = |a: f64, b: f64| assert!((b - a).abs() < 0.0001, "{a} != {b}");

        let rng = Box::new(FixedRng(0));
        let mut backoff = Backoff::new_with_rng(&config, Some(rng));

        for _ in 0..20 {
            assert_eq!(backoff.next().as_secs_f64(), init_backoff_secs);
        }

        let rng = Box::new(FixedRng(u64::MAX));
        let mut backoff = Backoff::new_with_rng(&config, Some(rng));

        for i in 0..20 {
            let value = (base.powi(i) * init_backoff_secs).min(max_backoff_secs);
            assert_fuzzy_eq(backoff.next().as_secs_f64(), value);
        }

        let rng = Box::new(FixedRng(u64::MAX / 2));
        let mut backoff = Backoff::new_with_rng(&config, Some(rng));

        let mut value = init_backoff_secs;
        for _ in 0..20 {
            assert_fuzzy_eq(backoff.next().as_secs_f64(), value);
            value =
                (init_backoff_secs + (value * base - init_backoff_secs) / 2.).min(max_backoff_secs);
        }
    }
}
