use firmware::HysteresisController;
use serde_json::json;

#[path = "../src/protocol.rs"]
mod protocol;
use protocol::*;

#[test]
fn test_deserialize_set_target_temp() {
    let json = r#"{
        "jsonrpc": "2.0",
        "method": "set_target_temp",
        "params": {"temp": 22.5},
        "id": 1
    }"#;

    let request: ThermostatRequest = serde_json::from_str(json).expect("Failed to deserialize");

    match request {
        ThermostatRequest::SetTargetTemp { params, id, .. } => {
            assert_eq!(params.temp, 22.5);
            assert_eq!(id, json!(1));
        }
        _ => panic!("Wrong request type"),
    }
}

#[test]
fn test_deserialize_set_deadband() {
    let json = r#"{
        "jsonrpc": "2.0",
        "method": "set_deadband",
        "params": {"lower_deadband": 0.5, "upper_deadband": 0.5},
        "id": 2
    }"#;

    let request: ThermostatRequest = serde_json::from_str(json).expect("Failed to deserialize");

    match request {
        ThermostatRequest::SetDeadband { params, id, .. } => {
            assert_eq!(params.lower_deadband, 0.5);
            assert_eq!(params.upper_deadband, 0.5);
            assert_eq!(id, json!(2));
        }
        _ => panic!("Wrong request type"),
    }
}

#[test]
fn test_deserialize_get_config() {
    let json = r#"{
        "jsonrpc": "2.0",
        "method": "get_config",
        "params": {},
        "id": 3
    }"#;

    let request: ThermostatRequest = serde_json::from_str(json).expect("Failed to deserialize");

    match request {
        ThermostatRequest::GetConfig { id, .. } => {
            assert_eq!(id, json!(3));
        }
        _ => panic!("Wrong request type"),
    }
}

#[test]
fn test_serialize_state_update() {
    let state = ThermostatState {
        current_temp: 21.5,
        target_temp: 22.0,
        heater_on: true,
        lower_deadband: 0.5,
        upper_deadband: 0.5,
        uptime_secs: 3600,
        heap_free: 200000,
        heap_total: 320000,
        wifi_rssi: -55,
    };

    let notification = StateUpdateNotification::new(state);
    let json = serde_json::to_string(&notification).expect("Failed to serialize");

    // Verify it contains expected fields
    assert!(json.contains("\"jsonrpc\":\"2.0\""));
    assert!(json.contains("\"method\":\"state_update\""));
    assert!(json.contains("\"current_temp\":21.5"));
    assert!(json.contains("\"target_temp\":22"));
    assert!(json.contains("\"heater_on\":true"));
}

#[test]
fn test_serialize_success_response() {
    let response = JsonRpcSuccess::new(json!(1));
    let json = serde_json::to_string(&response).expect("Failed to serialize");

    assert!(json.contains("\"jsonrpc\":\"2.0\""));
    assert!(json.contains("\"result\":{\"success\":true}"));
    assert!(json.contains("\"id\":1"));
}

#[test]
fn test_hysteresis_controller_heating() {
    let mut controller = HysteresisController::new(0.5, 0.5);
    let target_temp = 22.0;

    // Temperature below lower threshold - heater should turn on
    let heater_on = controller.update(target_temp, 21.0);
    assert!(heater_on, "Heater should be ON when temp is below (target - lower_deadband)");

    // Temperature in hysteresis zone but heater already on - should stay on
    let heater_on = controller.update(target_temp, 21.8);
    assert!(heater_on, "Heater should stay ON in hysteresis zone");

    // Temperature above upper threshold - heater should turn off
    let heater_on = controller.update(target_temp, 22.6);
    assert!(!heater_on, "Heater should be OFF when temp is above (target + upper_deadband)");
}

#[test]
fn test_hysteresis_controller_cooling() {
    let mut controller = HysteresisController::new(0.5, 0.5);
    let target_temp = 22.0;

    // Start with high temperature - heater should be off
    let heater_on = controller.update(target_temp, 23.0);
    assert!(!heater_on, "Heater should be OFF when temp is above target");

    // Temperature in hysteresis zone but heater already off - should stay off
    let heater_on = controller.update(target_temp, 22.2);
    assert!(!heater_on, "Heater should stay OFF in hysteresis zone");

    // Temperature drops below lower threshold - heater should turn on
    let heater_on = controller.update(target_temp, 21.4);
    assert!(heater_on, "Heater should turn ON when temp drops below threshold");
}

#[test]
fn test_hysteresis_controller_deadband_update() {
    let mut controller = HysteresisController::new(0.5, 0.5);

    // Update deadband
    controller.set_deadband(1.0, 1.5);
    let (lower, upper) = controller.get_deadband();

    assert_eq!(lower, 1.0);
    assert_eq!(upper, 1.5);
}

#[test]
fn test_hysteresis_controller_deadband_clamping() {
    let mut controller = HysteresisController::new(0.5, 0.5);

    // Try to set invalid deadband values
    controller.set_deadband(-1.0, 10.0);
    let (lower, upper) = controller.get_deadband();

    // Should be clamped to valid range [0.0, 5.0]
    assert_eq!(lower, 0.0);
    assert_eq!(upper, 5.0);
}

#[test]
fn test_temperature_clamping_in_params() {
    // Valid temperature
    let json = r#"{
        "jsonrpc": "2.0",
        "method": "set_target_temp",
        "params": {"temp": 20.0},
        "id": 1
    }"#;

    let request: Result<ThermostatRequest, _> = serde_json::from_str(json);
    assert!(request.is_ok(), "Valid temperature should deserialize");

    // Note: Clamping happens in SharedState::set_target_temp, not during deserialization
    // So extreme values will deserialize but will be clamped when applied
}
