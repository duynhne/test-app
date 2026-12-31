#[derive(Default)]
pub struct Settings(usize);
impl Settings {
    pub fn index(&self) -> usize {
        self.0
    }
    pub fn title(&self) -> &'static str {
        loi_core::SETTINGS[self.index()]
    }
    pub fn select(&mut self, i: usize) {
        if loi_core::pane(i).is_some() {
            self.0 = i;
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn startup_and_navigation() {
        let mut s = Settings::default();
        assert_eq!(s.title(), "General");
        for (idx, name) in loi_core::SETTINGS.iter().enumerate() {
            s.select(idx);
            assert_eq!(s.title(), *name);
        }
        s.select(80);
        assert_eq!(s.title(), "About");
    }
}
