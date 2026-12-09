use ringbuf::traits::{Consumer, Split};
use ringbuf::{HeapCons, HeapProd};

use crate::config::RING_CAPACITY;

pub type RingProducer = HeapProd<f32>;
pub type RingConsumer = HeapCons<f32>;

/// SPSC sample ring: producer lives in the capture callback, consumer in the DSP thread.
pub fn make_ring() -> (RingProducer, RingConsumer) {
    ringbuf::HeapRb::<f32>::new(RING_CAPACITY).split()
}

/// Move up to `scratch.len()` samples out of the ring. Returns the count written.
pub fn drain(cons: &mut RingConsumer, scratch: &mut [f32]) -> usize {
    let mut n = 0;
    while n < scratch.len() {
        match cons.try_pop() {
            Some(s) => {
                scratch[n] = s;
                n += 1;
            }
            None => break,
        }
    }
    n
}
