#[derive(Default)]
pub(crate) struct Visibility {
    pub last_activity: f64,
}

impl Visibility {
    pub fn reveal(&mut self, now: f64) {
        self.last_activity = now;
    }
    pub fn hidden(
        &mut self,
        now: f64,
        playing: bool,
        modal: bool,
        automatic: bool,
        pointer_moved: bool,
    ) -> bool {
        if pointer_moved || !playing || modal {
            self.reveal(now);
        }
        automatic && playing && !modal && now - self.last_activity >= 2.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn controls_hide_only_after_inactivity_and_return_on_pause_or_motion() {
        let mut v = Visibility::default();
        assert!(!v.hidden(1.9, true, false, true, false));
        assert!(v.hidden(2.1, true, false, true, false));
        assert!(!v.hidden(2.2, true, false, true, true));
        assert!(v.hidden(4.3, true, false, true, false));
        assert!(!v.hidden(4.4, false, false, true, false));
        assert!(!v.hidden(20.0, true, true, true, false));
        assert!(!v.hidden(30.0, true, false, false, false));
    }
}
