use firmware::HysteresisController;

#[test]
fn test_heating_cycle() {
    let mut controller = HysteresisController::new(0.5, 0.5);
    let target_temp = 22.0;

    // Temperature well below target - heater should turn on
    let heater_on = controller.update(target_temp, 20.0);
    assert!(
        heater_on,
        "Heater should be ON when temp is below (target - lower_deadband)"
    );

    // Temperature rising but still below target - heater should stay on
    let heater_on = controller.update(target_temp, 21.8);
    assert!(heater_on, "Heater should stay ON while temperature rises");

    // Temperature reaches target - heater should still be on (in hysteresis zone)
    let heater_on = controller.update(target_temp, 22.0);
    assert!(heater_on, "Heater should stay ON at target temperature");

    // Temperature exceeds upper threshold - heater should turn off
    let heater_on = controller.update(target_temp, 22.6);
    assert!(
        !heater_on,
        "Heater should turn OFF when temp exceeds (target + upper_deadband)"
    );
}

#[test]
fn test_cooling_cycle() {
    let mut controller = HysteresisController::new(0.5, 0.5);
    let target_temp = 22.0;

    // Start with high temperature - heater should be off
    let heater_on = controller.update(target_temp, 23.0);
    assert!(!heater_on, "Heater should be OFF when temp is above target");

    // Temperature falling but still above target - heater should stay off
    let heater_on = controller.update(target_temp, 22.2);
    assert!(
        !heater_on,
        "Heater should stay OFF while temperature falls"
    );

    // Temperature reaches target - heater should still be off (in hysteresis zone)
    let heater_on = controller.update(target_temp, 22.0);
    assert!(!heater_on, "Heater should stay OFF at target temperature");

    // Temperature drops below lower threshold - heater should turn on
    let heater_on = controller.update(target_temp, 21.4);
    assert!(
        heater_on,
        "Heater should turn ON when temp drops below (target - lower_deadband)"
    );
}

#[test]
fn test_hysteresis_prevents_oscillation() {
    let mut controller = HysteresisController::new(0.5, 0.5);
    let target_temp = 22.0;

    // Start with heater off
    controller.update(target_temp, 23.0);

    // Temperature oscillates around target - heater should remain stable
    let heater_on = controller.update(target_temp, 22.1);
    assert!(!heater_on, "Heater should stay OFF in hysteresis zone");

    let heater_on = controller.update(target_temp, 22.0);
    assert!(!heater_on, "Heater should stay OFF at target");

    let heater_on = controller.update(target_temp, 21.9);
    assert!(!heater_on, "Heater should stay OFF in hysteresis zone");

    // Only when it drops significantly should heater activate
    let heater_on = controller.update(target_temp, 21.4);
    assert!(heater_on, "Heater should turn ON below threshold");
}

#[test]
fn test_asymmetric_deadband() {
    let mut controller = HysteresisController::new(1.0, 0.5);
    let target_temp = 22.0;

    // Heater turns on at target - 1.0 = 21.0
    let heater_on = controller.update(target_temp, 21.1);
    assert!(!heater_on, "Heater should be OFF above lower threshold");

    let heater_on = controller.update(target_temp, 20.9);
    assert!(heater_on, "Heater should turn ON below lower threshold");

    // Heater turns off at target + 0.5 = 22.5
    let heater_on = controller.update(target_temp, 22.4);
    assert!(heater_on, "Heater should stay ON below upper threshold");

    let heater_on = controller.update(target_temp, 22.6);
    assert!(!heater_on, "Heater should turn OFF above upper threshold");
}

#[test]
fn test_set_deadband() {
    let mut controller = HysteresisController::new(0.5, 0.5);

    controller.set_deadband(1.0, 1.5);
    let (lower, upper) = controller.get_deadband();

    assert_eq!(lower, 1.0, "Lower deadband should be updated");
    assert_eq!(upper, 1.5, "Upper deadband should be updated");
}

#[test]
fn test_deadband_clamping() {
    let mut controller = HysteresisController::new(0.5, 0.5);

    // Try to set negative and excessive values
    controller.set_deadband(-1.0, 10.0);
    let (lower, upper) = controller.get_deadband();

    assert_eq!(lower, 0.0, "Lower deadband should be clamped to 0.0");
    assert_eq!(upper, 5.0, "Upper deadband should be clamped to 5.0");
}

#[test]
fn test_reset() {
    let mut controller = HysteresisController::new(0.5, 0.5);
    let target_temp = 22.0;

    // Turn heater on
    controller.update(target_temp, 20.0);

    // Reset should turn heater off
    controller.reset();

    // Temperature in hysteresis zone - heater should stay off after reset
    let heater_on = controller.update(target_temp, 22.0);
    assert!(
        !heater_on,
        "Heater should be OFF after reset, even at target temp"
    );
}

#[test]
fn test_extreme_temperatures() {
    let mut controller = HysteresisController::new(0.5, 0.5);
    let target_temp = 22.0;

    // Very cold
    let heater_on = controller.update(target_temp, 0.0);
    assert!(heater_on, "Heater should be ON at very low temperature");

    // Very hot
    let heater_on = controller.update(target_temp, 50.0);
    assert!(!heater_on, "Heater should be OFF at very high temperature");
}

#[test]
fn test_zero_deadband() {
    let mut controller = HysteresisController::new(0.0, 0.0);
    let target_temp = 22.0;

    // With zero deadband, heater toggles at exactly target temp
    // This is not recommended in practice but should work correctly

    let heater_on = controller.update(target_temp, 21.99);
    assert!(heater_on, "Heater should be ON below target");

    let heater_on = controller.update(target_temp, 22.01);
    assert!(!heater_on, "Heater should be OFF above target");
}
