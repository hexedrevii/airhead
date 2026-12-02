#[derive(Clone, Copy, PartialEq, Eq)]
pub enum TimerMode {
  Repeating,
  Once,
}

pub struct Timer {
  pub timeout: f32,
  time: f32,
  mode: TimerMode,
  finished: bool,
  times_finished: u32,
}

impl Timer {
  pub fn new(timeout: f32, mode: TimerMode) -> Self {
    Self {
      timeout,
      time: 0.0,
      mode: mode,
      finished: false,
      times_finished: 0,
    }
  }

  pub fn tick(&mut self, delta: f32) {
    self.times_finished = 0;

    if self.mode == TimerMode::Once && self.finished {
      return;
    }

    self.time += delta;
    if self.time >= self.timeout {
      match self.mode {
        TimerMode::Once => {
          self.time = self.timeout;
          self.finished = true;
          self.times_finished = 1;
        }

        TimerMode::Repeating => {
          if self.timeout >= 0.0 {
            self.times_finished = (self.time / self.timeout) as u32;
            self.time %= self.timeout;
          } else {
            self.times_finished = 1;
            self.time = 0.0;
          }

          self.finished = true;
        }
      }
    } else if self.mode == TimerMode::Repeating {
      self.finished = false;
    }
  }

  pub fn finished(&self) -> bool {
    self.finished
  }

  pub fn just_finished(&mut self) -> bool {
    self.times_finished > 0
  }
}
