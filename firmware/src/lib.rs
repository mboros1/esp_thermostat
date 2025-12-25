pub struct HysteresisController {
    lower_deadband: f32,
    upper_deadband: f32,
    heater_state: bool,
}

impl HysteresisController {
    pub fn new(lower_deadband: f32, upper_deadband: f32) -> Self {
        Self {
            lower_deadband,
            upper_deadband,
            heater_state: false,
        }
    }

    pub fn update(&mut self, target_temp: f32, current_temp: f32) -> bool {
        // Turn heater ON when temp drops below (target - lower_deadband)
        if current_temp < (target_temp - self.lower_deadband) {
            self.heater_state = true;
        }
        // Turn heater OFF when temp rises above (target + upper_deadband)
        else if current_temp > (target_temp + self.upper_deadband) {
            self.heater_state = false;
        }
        // Otherwise maintain current state (hysteresis zone)

        self.heater_state
    }

    pub fn set_deadband(&mut self, lower: f32, upper: f32) {
        self.lower_deadband = lower.clamp(0.0, 5.0);
        self.upper_deadband = upper.clamp(0.0, 5.0);
    }

    pub fn get_deadband(&self) -> (f32, f32) {
        (self.lower_deadband, self.upper_deadband)
    }

    pub fn reset(&mut self) {
        self.heater_state = false;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_heating_cycle() {
        let mut controller = HysteresisController::new(0.5, 0.5);
        let target_temp = 22.0;

        // Temperature below threshold - heater should turn on
        assert!(controller.update(target_temp, 21.0));

        // Temperature in hysteresis zone - heater should stay on
        assert!(controller.update(target_temp, 21.8));

        // Temperature exceeds upper threshold - heater should turn off
        assert!(!controller.update(target_temp, 22.6));
    }

    #[test]
    fn test_cooling_cycle() {
        let mut controller = HysteresisController::new(0.5, 0.5);
        let target_temp = 22.0;

        // Start high - heater off
        assert!(!controller.update(target_temp, 23.0));

        // In hysteresis zone - stays off
        assert!(!controller.update(target_temp, 22.2));

        // Drops below lower threshold - heater turns on
        assert!(controller.update(target_temp, 21.4));
    }

    #[test]
    fn test_deadband_update() {
        let mut controller = HysteresisController::new(0.5, 0.5);
        controller.set_deadband(1.0, 1.5);
        assert_eq!(controller.get_deadband(), (1.0, 1.5));
    }

    #[test]
    fn test_deadband_clamping() {
        let mut controller = HysteresisController::new(0.5, 0.5);
        controller.set_deadband(-1.0, 10.0);
        assert_eq!(controller.get_deadband(), (0.0, 5.0));
    }

    #[test]
    fn test_reset() {
        let mut controller = HysteresisController::new(0.5, 0.5);
        controller.update(22.0, 20.0); // Turn heater on
        controller.reset();
        assert!(!controller.update(22.0, 22.0)); // Should stay off after reset
    }
}
