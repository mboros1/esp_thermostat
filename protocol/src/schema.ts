import { z } from "zod";

// ============================================================================
// State & Events (ESP32 → CLI notifications)
// ============================================================================

export const ThermostatStateSchema = z.object({
  current_temp: z.number().describe("Current temperature in Celsius"),
  target_temp: z.number().describe("Target temperature in Celsius"),
  heater_on: z.boolean().describe("Whether heater relay is active"),
  lower_deadband: z.number().describe("Hysteresis lower deadband in Celsius"),
  upper_deadband: z.number().describe("Hysteresis upper deadband in Celsius"),
  uptime_secs: z.number().int().describe("Uptime in seconds"),
  heap_free: z.number().int().describe("Free heap memory in bytes"),
  heap_total: z.number().int().describe("Total heap memory in bytes"),
  wifi_rssi: z.number().int().describe("WiFi signal strength in dBm"),
});

export type ThermostatState = z.infer<typeof ThermostatStateSchema>;

// ============================================================================
// JSON-RPC 2.0 Base Types
// ============================================================================

export const JsonRpcVersionSchema = z.literal("2.0");

// Request (has id, expects response)
export const JsonRpcRequestSchema = z.object({
  jsonrpc: JsonRpcVersionSchema,
  method: z.string(),
  params: z.record(z.any()).optional(),
  id: z.union([z.string(), z.number()]),
});

// Notification (no id, no response expected)
export const JsonRpcNotificationSchema = z.object({
  jsonrpc: JsonRpcVersionSchema,
  method: z.string(),
  params: z.record(z.any()).optional(),
});

// Success Response
export const JsonRpcSuccessSchema = z.object({
  jsonrpc: JsonRpcVersionSchema,
  result: z.any(),
  id: z.union([z.string(), z.number()]),
});

// Error Response
export const JsonRpcErrorSchema = z.object({
  jsonrpc: JsonRpcVersionSchema,
  error: z.object({
    code: z.number().int(),
    message: z.string(),
    data: z.any().optional(),
  }),
  id: z.union([z.string(), z.number(), z.null()]),
});

export const JsonRpcResponseSchema = z.union([
  JsonRpcSuccessSchema,
  JsonRpcErrorSchema,
]);

export const JsonRpcMessageSchema = z.union([
  JsonRpcRequestSchema,
  JsonRpcNotificationSchema,
  JsonRpcResponseSchema,
]);

// ============================================================================
// Method-Specific Schemas
// ============================================================================

// CLI → ESP32: Set target temperature
export const SetTargetTempParamsSchema = z.object({
  temp: z
    .number()
    .min(10)
    .max(35)
    .describe("Target temperature 10-35°C"),
});

export const SetTargetTempRequestSchema = JsonRpcRequestSchema.extend({
  method: z.literal("set_target_temp"),
  params: SetTargetTempParamsSchema,
});

export type SetTargetTempRequest = z.infer<typeof SetTargetTempRequestSchema>;

// CLI → ESP32: Set deadband thresholds
export const SetDeadbandParamsSchema = z.object({
  lower_deadband: z
    .number()
    .min(0)
    .max(5)
    .describe("Lower deadband threshold in Celsius"),
  upper_deadband: z
    .number()
    .min(0)
    .max(5)
    .describe("Upper deadband threshold in Celsius"),
});

export const SetDeadbandRequestSchema = JsonRpcRequestSchema.extend({
  method: z.literal("set_deadband"),
  params: SetDeadbandParamsSchema,
});

export type SetDeadbandRequest = z.infer<typeof SetDeadbandRequestSchema>;

// CLI → ESP32: Get current configuration
export const GetConfigRequestSchema = JsonRpcRequestSchema.extend({
  method: z.literal("get_config"),
  params: z.object({}).optional(),
});

export type GetConfigRequest = z.infer<typeof GetConfigRequestSchema>;

// ESP32 → CLI: State update notification
export const StateUpdateNotificationSchema = JsonRpcNotificationSchema.extend({
  method: z.literal("state_update"),
  params: ThermostatStateSchema,
});

export type StateUpdateNotification = z.infer<
  typeof StateUpdateNotificationSchema
>;

// ============================================================================
// Union of all valid messages
// ============================================================================

export const ThermostatMessageSchema = z.discriminatedUnion("method", [
  SetTargetTempRequestSchema,
  SetDeadbandRequestSchema,
  GetConfigRequestSchema,
  StateUpdateNotificationSchema,
]);

// Success response schema
export const SuccessResultSchema = z.object({
  success: z.literal(true),
});

// ============================================================================
// Type exports
// ============================================================================

export type JsonRpcRequest = z.infer<typeof JsonRpcRequestSchema>;
export type JsonRpcNotification = z.infer<typeof JsonRpcNotificationSchema>;
export type JsonRpcResponse = z.infer<typeof JsonRpcResponseSchema>;
export type JsonRpcMessage = z.infer<typeof JsonRpcMessageSchema>;
export type ThermostatMessage = z.infer<typeof ThermostatMessageSchema>;
