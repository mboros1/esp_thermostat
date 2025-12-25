use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ThermostatState {
    pub current_temp: f32,
    pub target_temp: f32,
    pub heater_on: bool,
    pub lower_deadband: f32,
    pub upper_deadband: f32,
    pub uptime_secs: u32,
    pub heap_free: u32,
    pub heap_total: u32,
    pub wifi_rssi: i32,
}

#[derive(Debug, Deserialize)]
#[serde(tag = "method")]
pub enum ThermostatRequest {
    #[serde(rename = "set_target_temp")]
    SetTargetTemp {
        jsonrpc: String,
        params: SetTargetTempParams,
        id: Value,
    },
    #[serde(rename = "set_deadband")]
    SetDeadband {
        jsonrpc: String,
        params: SetDeadbandParams,
        id: Value,
    },
    #[serde(rename = "get_config")]
    GetConfig {
        jsonrpc: String,
        #[serde(default)]
        params: Option<Value>,
        id: Value,
    },
}

#[derive(Debug, Deserialize)]
pub struct SetTargetTempParams {
    pub temp: f32,
}

#[derive(Debug, Deserialize)]
pub struct SetDeadbandParams {
    pub lower_deadband: f32,
    pub upper_deadband: f32,
}

#[derive(Debug, Serialize)]
pub struct StateUpdateNotification {
    pub jsonrpc: &'static str,
    pub method: &'static str,
    pub params: ThermostatState,
}

impl StateUpdateNotification {
    pub fn new(state: ThermostatState) -> Self {
        Self {
            jsonrpc: "2.0",
            method: "state_update",
            params: state,
        }
    }
}

#[derive(Debug, Serialize)]
pub struct JsonRpcSuccess {
    pub jsonrpc: &'static str,
    pub result: SuccessResult,
    pub id: Value,
}

#[derive(Debug, Serialize)]
pub struct SuccessResult {
    pub success: bool,
}

#[derive(Debug, Serialize)]
pub struct JsonRpcError {
    pub jsonrpc: &'static str,
    pub error: ErrorObject,
    pub id: Value,
}

#[derive(Debug, Serialize)]
pub struct ErrorObject {
    pub code: i32,
    pub message: String,
}

impl JsonRpcSuccess {
    pub fn new(id: Value) -> Self {
        Self {
            jsonrpc: "2.0",
            result: SuccessResult { success: true },
            id,
        }
    }
}

impl JsonRpcError {
    pub fn new(code: i32, message: impl Into<String>, id: Value) -> Self {
        Self {
            jsonrpc: "2.0",
            error: ErrorObject {
                code,
                message: message.into(),
            },
            id,
        }
    }
}
