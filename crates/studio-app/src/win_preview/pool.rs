//! Recycle preview buffers without retaining more than four frames.
use eframe::egui::Color32;
use std::sync::Mutex;

const MAX_POOLED: usize = 4;
struct FramePool(Vec<Vec<Color32>>);
static POOL: Mutex<FramePool> = Mutex::new(FramePool(Vec::new()));

impl FramePool {
    fn take(&mut self, len: usize) -> Vec<Color32> {
        if let Some(i) = self
            .0
            .iter()
            .position(|b| b.capacity() >= len && b.capacity() / 2 <= len)
        {
            self.0.swap_remove(i)
        } else {
            Vec::with_capacity(len)
        }
    }

    fn recycle(&mut self, mut buffer: Vec<Color32>) {
        if self.0.len() >= MAX_POOLED {
            self.0.remove(0);
        }
        buffer.clear();
        self.0.push(buffer);
    }
}

pub fn take_frame_buffer(len: usize) -> Vec<Color32> {
    POOL.lock()
        .map_or_else(|_| Vec::with_capacity(len), |mut pool| pool.take(len))
}

pub fn recycle_frame_buffer(buffer: Vec<Color32>) {
    if let Ok(mut pool) = POOL.lock() {
        pool.recycle(buffer);
    }
}

pub fn clear_frame_buffers() {
    if let Ok(mut pool) = POOL.lock() {
        pool.0.clear();
    }
}

#[test]
fn a_returned_buffer_is_reused_without_allocating() {
    let mut pool = FramePool(Vec::new());
    let first = vec![Color32::RED; 64];
    let address = first.as_ptr();
    pool.recycle(first);
    let second = pool.take(64);
    assert!(second.is_empty());
    assert_eq!(second.as_ptr(), address);
    assert!(pool.0.is_empty());
}

#[test]
fn pool_bounds_retained_frames_and_skips_oversized_buffers() {
    let mut pool = FramePool(Vec::new());
    for _ in 0..MAX_POOLED + 2 {
        pool.recycle(Vec::with_capacity(256));
    }
    assert_eq!(pool.0.len(), MAX_POOLED);
    let _small = pool.take(16);
    assert_eq!(pool.0.len(), MAX_POOLED);
}
