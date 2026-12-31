use crate::device::SimObj;

struct Environment {
    devices: Vec<Box<dyn SimObj>>,
    time: u64,
}

impl Environment {
    pub fn new(devices: Vec<Box<dyn SimObj>>) -> Self {
        Self {
            time: 0,
            devices,
        }
    }
    pub fn load_devices(&mut self, devices: Vec<Box<dyn SimObj>>) {
        self.devices.extend(devices);
    }
    pub fn step(&mut self) {
        for d in &mut self.devices {
            self.time += 1;
            d.tick(self.time);
        }
    }
    pub fn reset_sim(&mut self) {
        for d in &mut self.devices {
            d.reset();
        }
        self.time = 0;
    }
    pub fn run_timed(&mut self, tick_count: u64) {
        for _ in 0..tick_count {
            self.step();
        }
    }
}
