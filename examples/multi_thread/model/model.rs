#![forbid(unsafe_code)]

use std::sync::atomic::{AtomicUsize, Ordering};

#[cfg(feature = "loom")]
use loom as backend;
#[cfg(feature = "shuttle")]
use shuttle as backend;

mod candidate;
mod harness;

// Bookkeeping for the harness, kept outside the modelled program state.
static SPAWNED: AtomicUsize = AtomicUsize::new(0);

pub mod runtime {
    pub use super::backend::sync;

    pub mod thread {
        use super::super::{backend, Ordering, SPAWNED};
        pub use backend::thread::{yield_now, JoinHandle};

        pub fn spawn<F, T>(f: F) -> JoinHandle<T>
        where
            F: FnOnce() -> T + Send + 'static,
            T: Send + 'static,
        {
            SPAWNED.fetch_add(1, Ordering::Relaxed);
            backend::thread::spawn(f)
        }
    }
}

fn verify(input: u8) {
    SPAWNED.store(0, Ordering::Relaxed);
    harness::verify(input);
    assert_eq!(
        SPAWNED.load(Ordering::Relaxed),
        harness::WORKERS,
        "the candidate must spawn all its workers through the model runtime"
    );
}

#[test]
fn concurrent_workers() {
    for &input in harness::INPUTS {
        #[cfg(feature = "loom")]
        {
            println!("Loom input {input}, up to 2 preemptions and 1000 schedules");
            let mut model = loom::model::Builder::new();
            model.preemption_bound = Some(2);
            model.max_permutations = Some(1000);
            model.max_branches = 1000;
            model.check(move || verify(input));
        }
        #[cfg(feature = "shuttle")]
        {
            let iterations: usize = std::env::var("SHUTTLE_ITERATIONS")
                .expect("SHUTTLE_ITERATIONS")
                .parse()
                .expect("positive schedule count");
            println!("Shuttle input {input}, {iterations} sampled schedules");
            shuttle::check_random(move || verify(input), iterations);
        }
    }
}
