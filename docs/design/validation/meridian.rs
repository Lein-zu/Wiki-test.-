//! Meridian layout and read admission. Standalone Phase 2 validation module.
//! rustc --edition=2021 --test meridian.rs -o meridian-tests
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Task {
    Article,
    Canvas,
    Split,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Preferences {
    pub nav: Option<u16>,
    pub inspector: Option<u16>,
    pub focus: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Layout {
    pub rail: u16,
    pub nav: u16,
    pub center: u16,
    pub inspector: u16,
    pub split: bool,
}

impl Preferences {
    pub fn resolve(self, width: u16, task: Task) -> Layout {
        let rail = if self.focus || width < 480 { 0 } else { 48 };
        let available = width - rail;
        let split = task == Task::Split && available >= 808;
        let floor = match task {
            Task::Split if split => 808,
            Task::Canvas => 640,
            _ => 560,
        };
        let budget = available.saturating_sub(floor);
        let mut nav = self.nav.map_or(0, |n| n.clamp(180, 340));
        let mut inspector = self.inspector.map_or(0, |n| n.clamp(240, 360));
        if self.focus || width < 1080 || nav + inspector > budget {
            inspector = 0;
        }
        if self.focus || width < 800 || nav > budget {
            nav = 0;
        }
        Layout {
            rail,
            nav,
            center: available - nav - inspector,
            inspector,
            split,
        }
    }
}

/// Match a disposable read against the current view. Never drop a write receipt here.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ReadKey {
    pub generation: u32,
    pub epoch: u64,
    pub view: u64,
    pub request: u64,
}

#[derive(Default)]
pub struct ReadSlot(Option<ReadKey>);

impl ReadSlot {
    pub fn begin(&mut self, key: ReadKey) {
        self.0 = Some(key);
    }

    pub fn invalidate(&mut self) {
        self.0 = None;
    }

    pub fn accept(&mut self, key: ReadKey) -> bool {
        if self.0 == Some(key) {
            self.invalidate();
            true
        } else {
            false
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DEFAULT: Preferences = Preferences {
        nav: Some(222),
        inspector: Some(264),
        focus: false,
    };

    #[test]
    fn fit_and_restore() {
        let wide = DEFAULT.resolve(1366, Task::Canvas);
        assert_eq!((wide.nav, wide.center, wide.inspector), (222, 832, 264));
        assert_eq!(DEFAULT.resolve(1120, Task::Canvas).center, 850);
        assert_eq!(DEFAULT.resolve(1120, Task::Article).center, 586);
        assert_eq!(DEFAULT.resolve(799, Task::Canvas).center, 751);
        assert_eq!(DEFAULT.resolve(1366, Task::Canvas), wide);
        assert!(!DEFAULT.resolve(855, Task::Split).split);
        assert!(DEFAULT.resolve(856, Task::Split).split);
    }

    #[test]
    fn no_lost_width_or_overlap() {
        for width in 0..=4096 {
            for task in [Task::Article, Task::Canvas, Task::Split] {
                for nav in [None, Some(0), Some(222), Some(u16::MAX)] {
                    for inspector in [None, Some(0), Some(264), Some(u16::MAX)] {
                        let p = Preferences {
                            nav,
                            inspector,
                            focus: false,
                        };
                        let l = p.resolve(width, task);
                        assert_eq!(l.rail + l.nav + l.center + l.inspector, width);
                        let floor = if l.split {
                            808
                        } else if task == Task::Canvas {
                            640
                        } else {
                            560
                        };
                        assert!(l.center >= floor.min(width - l.rail));
                        assert!(l.nav == 0 || (180..=340).contains(&l.nav));
                        assert!(l.inspector == 0 || (240..=360).contains(&l.inspector));
                        let focus = Preferences { focus: true, ..p };
                        assert_eq!(focus.resolve(width, task).center, width);
                    }
                }
            }
        }
    }

    #[test]
    fn latest_read_only_once() {
        let mut slot = ReadSlot::default();
        let a = ReadKey {
            generation: 7,
            epoch: 0,
            view: 2,
            request: 3,
        };
        let b = ReadKey { request: 4, ..a };
        slot.begin(a);
        slot.begin(b);
        assert!(!slot.accept(a));
        assert!(slot.accept(b));
        assert!(!slot.accept(b));
        slot.begin(b);
        slot.invalidate();
        assert!(!slot.accept(b));
        slot.begin(ReadKey { epoch: 1, ..b });
        assert!(!slot.accept(b));
    }
}
