//! Playing a take to a port (MID-14), on a thread of its own, as a script
//! can't keep time while it does other things.

use std::collections::BTreeSet;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Condvar, Mutex, PoisonError};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

/// Notes and pedals that are down, which must come up if the take is
/// stopped in the middle: each as its channel and number.
#[derive(Default)]
pub(crate) struct Down {
    notes: BTreeSet<(u8, u8)>,
    pedals: BTreeSet<u8>,
}

impl Down {
    pub fn note(&mut self, bytes: &[u8]) {
        let &[status, number, value] = bytes else {
            return;
        };
        let channel = status & 0x0F;
        match (status & 0xF0, value) {
            (0x90, 1..) => {
                self.notes.insert((channel, number));
            }
            (0x80 | 0x90, _) => {
                self.notes.remove(&(channel, number));
            }
            (0xB0, 64..) if number == 64 => {
                self.pedals.insert(channel);
            }
            (0xB0, _) if number == 64 => {
                self.pedals.remove(&channel);
            }
            _ => {}
        }
    }

    /// The messages that bring everything up.
    pub fn up(&self) -> Vec<[u8; 3]> {
        let pedals = self.pedals.iter().map(|c| [0xB0 | c, 64, 0]);
        let notes = self.notes.iter().map(|(c, n)| [0x80 | c, *n, 64]);
        pedals.chain(notes).collect()
    }
}

type Stop = Arc<(Mutex<bool>, Condvar)>;

pub(crate) struct Player {
    stop: Stop,
    /// It reached its end by itself.
    finished: Arc<AtomicBool>,
    thread: Option<JoinHandle<()>>,
}

impl Player {
    /// `take` is milliseconds from the start and the message, in order.
    /// `done` is called if it isn't stopped before its end.
    pub fn start(
        take: Vec<(f64, Vec<u8>)>,
        mut send: impl FnMut(&[u8]) + Send + 'static,
        done: impl FnOnce() + Send + 'static,
    ) -> Self {
        let stop = Stop::default();
        let finished = Arc::new(AtomicBool::new(false));
        let (stopped, end) = (Arc::clone(&stop), Arc::clone(&finished));
        let thread = std::thread::spawn(move || {
            let started = Instant::now();
            let mut down = Down::default();
            for (time, bytes) in take {
                // From the start each time, so lateness never adds up.
                if !wait_until(&stopped, started + Duration::from_secs_f64(time / 1000.0)) {
                    down.up().iter().for_each(|m| send(m));
                    return;
                }
                down.note(&bytes);
                send(&bytes);
            }
            end.store(true, Ordering::SeqCst);
            done();
        });
        Player {
            stop,
            finished,
            thread: Some(thread),
        }
    }

    pub fn finished(&self) -> bool {
        self.finished.load(Ordering::SeqCst)
    }
}

/// A system wakes a thread from a long sleep up to 5 ms late (macOS 15) or
/// 15 (Windows), which can be heard; from a very short one, hardly late at
/// all. So the last of the wait is many short ones: 0.3 ms late at worst on
/// the maintainer's Mac, for 1% of one processor core.
const LAST_STRETCH: Duration = Duration::from_millis(20);
const SHORT: Duration = Duration::from_micros(500);

/// Whether the time came, rather than someone stopping it.
fn wait_until(stop: &Stop, time: Instant) -> bool {
    let (stopped, changed) = &**stop;
    loop {
        let stopped = stopped.lock().unwrap_or_else(PoisonError::into_inner);
        if *stopped {
            return false;
        }
        let left = time.saturating_duration_since(Instant::now());
        if left.is_zero() {
            return true;
        }
        if left > LAST_STRETCH {
            let _ = changed.wait_timeout(stopped, left - LAST_STRETCH);
        } else {
            drop(stopped);
            std::thread::sleep(left.min(SHORT));
        }
    }
}

/// Stopping waits until the notes are up, which is at once.
impl Drop for Player {
    fn drop(&mut self) {
        let (stopped, changed) = &*self.stop;
        *stopped.lock().unwrap_or_else(PoisonError::into_inner) = true;
        changed.notify_all();
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    type Sent = Arc<Mutex<Vec<(f64, Vec<u8>)>>>;

    fn play(take: &[(f64, &[u8])]) -> (Player, Sent) {
        let sent = Sent::default();
        let (into, started) = (Arc::clone(&sent), Instant::now());
        let take = take.iter().map(|(t, b)| (*t, b.to_vec())).collect();
        let send = move |b: &[u8]| {
            let time = started.elapsed().as_secs_f64() * 1000.0;
            into.lock().unwrap().push((time, b.to_vec()));
        };
        (Player::start(take, send, || {}), sent)
    }

    #[test]
    fn mid_14_a_take_is_played_in_time() {
        let (player, sent) = play(&[(50.0, &[0x90, 60, 90]), (150.0, &[0x80, 60, 64])]);
        for _ in 0..200 {
            if player.finished() {
                break;
            }
            std::thread::sleep(Duration::from_millis(10));
        }
        assert!(player.finished());
        let sent = sent.lock().unwrap();
        assert_eq!(sent.len(), 2);
        // Never early; how late is up to a busy test machine.
        assert!(sent[0].0 >= 50.0 && sent[1].0 >= 150.0, "{sent:?}");
    }

    #[test]
    fn mid_14_stopping_ends_the_notes_that_sound() {
        let (player, sent) = play(&[
            (0.0, &[0x91, 60, 90]),
            (0.0, &[0x91, 64, 90]),
            (0.0, &[0xB1, 64, 127]),
            (0.0, &[0x91, 60, 0]),
            (60_000.0, &[0x81, 64, 64]),
        ]);
        while sent.lock().unwrap().len() < 4 {
            std::thread::sleep(Duration::from_millis(5));
        }
        drop(player);
        let sent: Vec<Vec<u8>> = sent.lock().unwrap().iter().map(|s| s.1.clone()).collect();
        assert_eq!(sent[4..], [vec![0xB1, 64, 0], vec![0x81, 64, 64]]);
    }
}
