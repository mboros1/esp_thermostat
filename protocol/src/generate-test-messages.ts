#!/usr/bin/env bun
/**
 * Generates sample JSON-RPC messages for integration testing
 * Validates that Zod schemas produce JSON compatible with Rust serde types
 */

import { writeFileSync } from 'fs';
import { join } from 'path';
import {
  SetTargetTempRequestSchema,
  SetDeadbandRequestSchema,
  GetConfigRequestSchema,
  StateUpdateNotificationSchema,
  JsonRpcSuccessSchema,
} from './schema';

// Sample request messages
const sampleRequests = {
  set_target_temp: {
    jsonrpc: '2.0',
    method: 'set_target_temp',
    params: { temp: 22.5 },
    id: 1,
  },
  set_deadband: {
    jsonrpc: '2.0',
    method: 'set_deadband',
    params: { lower_deadband: 0.5, upper_deadband: 0.5 },
    id: 2,
  },
  get_config: {
    jsonrpc: '2.0',
    method: 'get_config',
    params: {},
    id: 3,
  },
};

// Sample response messages
const sampleResponses = {
  success: {
    jsonrpc: '2.0',
    result: { success: true },
    id: 1,
  },
  state_update: {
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
  },
};

// Validate all messages against schemas
console.log('Validating sample messages...\n');

try {
  console.log('✓ set_target_temp request:');
  const setTempResult = SetTargetTempRequestSchema.parse(sampleRequests.set_target_temp);
  console.log(JSON.stringify(setTempResult, null, 2));
  console.log();

  console.log('✓ set_deadband request:');
  const setDeadbandResult = SetDeadbandRequestSchema.parse(sampleRequests.set_deadband);
  console.log(JSON.stringify(setDeadbandResult, null, 2));
  console.log();

  console.log('✓ get_config request:');
  const getConfigResult = GetConfigRequestSchema.parse(sampleRequests.get_config);
  console.log(JSON.stringify(getConfigResult, null, 2));
  console.log();

  console.log('✓ success response:');
  const successResult = JsonRpcSuccessSchema.parse(sampleResponses.success);
  console.log(JSON.stringify(successResult, null, 2));
  console.log();

  console.log('✓ state_update notification:');
  const stateUpdateResult = StateUpdateNotificationSchema.parse(sampleResponses.state_update);
  console.log(JSON.stringify(stateUpdateResult, null, 2));
  console.log();

  // Write test messages to file for Rust tests
  const testData = {
    requests: sampleRequests,
    responses: sampleResponses,
  };

  const outputPath = join(__dirname, '../test-messages.json');
  writeFileSync(outputPath, JSON.stringify(testData, null, 2));
  console.log(`\n✓ Test messages written to: ${outputPath}`);

  console.log('\n✅ All messages validated successfully!');
} catch (error) {
  console.error('❌ Validation error:', error);
  process.exit(1);
}
