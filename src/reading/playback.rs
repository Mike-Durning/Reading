use super::{PlaybackState, Reader};

impl Reader {
    pub fn play(&mut self, now: f64) {
        if self.words.is_empty() || self.playing() {
            return;
        }
        if self.finished() {
            self.position = 0;
            self.remaining = self.duration();
        }
        if self.remaining <= 0.0 {
            self.remaining = self.duration();
        }
        self.deadline = now + self.remaining;
        self.word_started = now - (self.duration() - self.remaining);
        self.last_tick = now;
        self.state = PlaybackState::Playing;
    }

    pub fn pause(&mut self, now: f64) {
        self.tick(now);
        if self.playing() {
            self.remaining = (self.deadline - now).max(0.0);
            self.state = PlaybackState::Paused;
        }
    }

    pub fn stop(&mut self, now: f64) {
        self.pause(now);
        self.position = 0;
        self.state = PlaybackState::Idle;
        self.remaining = self.duration();
    }

    pub fn restart(&mut self, now: f64) {
        self.stop(now);
        self.play(now);
    }

    pub fn seek(&mut self, position: usize, now: f64) {
        self.pause(now);
        self.position = position.min(self.words.len().saturating_sub(1));
        self.state = if position >= self.words.len() && !self.words.is_empty() {
            PlaybackState::Finished
        } else {
            PlaybackState::Paused
        };
        self.remaining = self.duration();
    }

    pub fn step(&mut self, amount: i32, now: f64) {
        let index = self.position.saturating_add_signed(amount as isize);
        self.seek(index.min(self.words.len().saturating_sub(1)), now);
    }
}
