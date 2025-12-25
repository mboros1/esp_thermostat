#!/usr/bin/env bun
/**
 * Protocol validation tests
 * Tests that our Zod schemas can parse messages from the Rust firmware
 */

import {
  SetTargetTempRequestSchema,
  SetDeadbandRequestSchema,
  GetConfigRequestSchema,
  StateUpdateNotificationSchema,
  JsonRpcSuccessSchema,
  type ThermostatState,
} from '@thermostat/protocol';

let passedTests = 0;
let failedTests = 0;

function test(name: string, fn: () => void) {
  try {
    fn();
    console.log(`✓ ${name}`);
    passedTests++;
  } catch (error) {
    console.error(`✗ ${name}`);
    console.error(`  ${error}`);
    failedTests++;
  }
}

// Test parsing requests (CLI -> Firmware)
test('Parse set_target_temp request', () => {
  const json = JSON.stringify({
    jsonrpc: '2.0',
    method: 'set_target_temp',
    params: { temp: 22.5 },
    id: 1,
  });

  const parsed = SetTargetTempRequestSchema.parse(JSON.parse(json));
  if (parsed.params.temp !== 22.5) throw new Error('temp mismatch');
  if (parsed.id !== 1) throw new Error('id mismatch');
});

test('Parse set_deadband request', () => {
  const json = JSON.stringify({
    jsonrpc: '2.0',
    method: 'set_deadband',
    params: { lower_deadband: 0.5, upper_deadband: 0.5 },
    id: 2,
  });

  const parsed = SetDeadbandRequestSchema.parse(JSON.parse(json));
  if (parsed.params.lower_deadband !== 0.5) throw new Error('lower_deadband mismatch');
  if (parsed.params.upper_deadband !== 0.5) throw new Error('upper_deadband mismatch');
});

test('Parse get_config request', () => {
  const json = JSON.stringify({
    jsonrpc: '2.0',
    method: 'get_config',
    params: {},
    id: 3,
  });

  const parsed = GetConfigRequestSchema.parse(JSON.parse(json));
  if (parsed.id !== 3) throw new Error('id mismatch');
});

// Test parsing responses (Firmware -> CLI)
test('Parse success response', () => {
  const json = JSON.stringify({
    jsonrpc: '2.0',
    result: { success: true },
    id: 1,
  });

  const parsed = JsonRpcSuccessSchema.parse(JSON.parse(json));
  if (!parsed.result.success) throw new Error('success flag should be true');
  if (parsed.id !== 1) throw new Error('id mismatch');
});

test('Parse state_update notification', () => {
  const json = JSON.stringify({
    jsonrpc: '2.0',
    method: 'state_update',
    params: {
      current_temp: 21.5,
      target_temp: 22.0,
      heater_on: true,
      lower_deadband: 0.5,
      upper_deadband: 0.5,
      uptime_secs: 3600,
      heap_free: 200000,
      heap_total: 320000,
      wifi_rssi: -55,
    },
  });

  const parsed = StateUpdateNotificationSchema.parse(JSON.parse(json));
  const state = parsed.params;

  if (state.current_temp !== 21.5) throw new Error('current_temp mismatch');
  if (state.target_temp !== 22.0) throw new Error('target_temp mismatch');
  if (state.heater_on !== true) throw new Error('heater_on mismatch');
  if (state.lower_deadband !== 0.5) throw new Error('lower_deadband mismatch');
  if (state.upper_deadband !== 0.5) throw new Error('upper_deadband mismatch');
  if (state.uptime_secs !== 3600) throw new Error('uptime_secs mismatch');
});

// Test validation rules
test('Reject invalid temperature (too low)', () => {
  try {
    SetTargetTempRequestSchema.parse({
      jsonrpc: '2.0',
      method: 'set_target_temp',
      params: { temp: 5.0 }, // Below minimum of 10
      id: 1,
    });
    throw new Error('Should have thrown validation error');
  } catch (error: any) {
    if (!error.message?.includes('Number must be greater than or equal to 10')) {
      throw new Error(`Unexpected error: ${error.message}`);
    }
  }
});

test('Reject invalid temperature (too high)', () => {
  try {
    SetTargetTempRequestSchema.parse({
      jsonrpc: '2.0',
      method: 'set_target_temp',
      params: { temp: 40.0 }, // Above maximum of 35
      id: 1,
    });
    throw new Error('Should have thrown validation error');
  } catch (error: any) {
    if (!error.message?.includes('Number must be less than or equal to 35')) {
      throw new Error(`Unexpected error: ${error.message}`);
    }
  }
});

test('Reject invalid deadband (negative)', () => {
  try {
    SetDeadbandRequestSchema.parse({
      jsonrpc: '2.0',
      method: 'set_deadband',
      params: { lower_deadband: -1.0, upper_deadband: 0.5 },
      id: 1,
    });
    throw new Error('Should have thrown validation error');
  } catch (error: any) {
    if (!error.message?.includes('Number must be greater than or equal to 0')) {
      throw new Error(`Unexpected error: ${error.message}`);
    }
  }
});

test('Reject invalid deadband (too high)', () => {
  try {
    SetDeadbandRequestSchema.parse({
      jsonrpc: '2.0',
      method: 'set_deadband',
      params: { lower_deadband: 0.5, upper_deadband: 10.0 }, // Above maximum of 5
      id: 1,
    });
    throw new Error('Should have thrown validation error');
  } catch (error: any) {
    if (!error.message?.includes('Number must be less than or equal to 5')) {
      throw new Error(`Unexpected error: ${error.message}`);
    }
  }
});

// Test roundtrip serialization
test('Roundtrip serialization of state_update', () => {
  const original: ThermostatState = {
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

  const notification = {
    jsonrpc: '2.0' as const,
    method: 'state_update' as const,
    params: original,
  };

  // Serialize and parse
  const json = JSON.stringify(notification);
  const parsed = StateUpdateNotificationSchema.parse(JSON.parse(json));

  // Verify all fields match
  const keys = Object.keys(original) as (keyof ThermostatState)[];
  for (const key of keys) {
    if (parsed.params[key] !== original[key]) {
      throw new Error(`Mismatch for ${key}: ${parsed.params[key]} !== ${original[key]}`);
    }
  }
});

// Test that string IDs work (JSON-RPC allows string or number IDs)
test('Support string IDs', () => {
  const json = JSON.stringify({
    jsonrpc: '2.0',
    method: 'set_target_temp',
    params: { temp: 22.5 },
    id: 'abc-123',
  });

  const parsed = SetTargetTempRequestSchema.parse(JSON.parse(json));
  if (parsed.id !== 'abc-123') throw new Error('string id not preserved');
});

// Summary
console.log('\n' + '='.repeat(50));
console.log(`Tests passed: ${passedTests}`);
console.log(`Tests failed: ${failedTests}`);
console.log('='.repeat(50));

if (failedTests > 0) {
  process.exit(1);
}

console.log('\n✅ All protocol tests passed!');
