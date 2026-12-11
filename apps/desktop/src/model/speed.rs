use qd_daemon::{TransferStatus, TransferView};
use std::collections::HashMap;
use std::time::{Duration, Instant};

// ---------------------------------------------------------------- throughput

#[derive(Debug, Clone, Copy)]
struct Sample {
    bytes: u64,
    at: Instant,
    rate: f64,
}

const RATE_WINDOW: Duration = Duration::from_millis(250);
const RATE_IDLE: Duration = Duration::from_secs(3);

/// Throughput is sampled only when bytes move, so a redraw never decays the rate.
#[derive(Debug, Default)]
pub struct SpeedTracker {
    samples: HashMap<String, Sample>,
}

impl SpeedTracker {
    pub fn rate(&mut self, transfer: &TransferView) -> f64 {
        if transfer.status != TransferStatus::Active {
            self.samples.remove(&transfer.id);
            return 0.0;
        }
        let now = Instant::now();
        let Some(prev) = self.samples.get(&transfer.id).copied() else {
            self.samples.insert(
                transfer.id.clone(),
                Sample {
                    bytes: transfer.transferred,
                    at: now,
                    rate: 0.0,
                },
            );
            return 0.0;
        };
        if transfer.transferred < prev.bytes {
            self.samples.insert(
                transfer.id.clone(),
                Sample {
                    bytes: transfer.transferred,
                    at: now,
                    rate: 0.0,
                },
            );
            return 0.0;
        }
        if transfer.transferred == prev.bytes {
            if now.duration_since(prev.at) >= RATE_IDLE && prev.rate > 0.0 {
                let rate = prev.rate * 0.9;
                self.samples.insert(
                    transfer.id.clone(),
                    Sample {
                        bytes: prev.bytes,
                        at: now,
                        rate,
                    },
                );
                return rate;
            }
            return prev.rate;
        }
        let elapsed = now.duration_since(prev.at).as_secs_f64();
        if elapsed < RATE_WINDOW.as_secs_f64() {
            return prev.rate;
        }
        let instant = (transfer.transferred - prev.bytes) as f64 / elapsed;
        let rate = if prev.rate > 0.0 {
            prev.rate * 0.7 + instant * 0.3
        } else {
            instant
        };
        self.samples.insert(
            transfer.id.clone(),
            Sample {
                bytes: transfer.transferred,
                at: now,
                rate,
            },
        );
        rate
    }

    pub fn forget(&mut self, id: &str) {
        self.samples.remove(id);
    }

    pub fn clear(&mut self) {
        self.samples.clear();
    }
}
