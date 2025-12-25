#!/usr/bin/env bun
import { zodToJsonSchema } from "zod-to-json-schema";
import {
  ThermostatMessageSchema,
  ThermostatStateSchema,
  SetTargetTempParamsSchema,
  SetDeadbandParamsSchema,
} from "./schema.ts";
import { writeFileSync, mkdirSync } from "fs";
import { join } from "path";

const schema = {
  $schema: "http://json-schema.org/draft-07/schema#",
  title: "Thermostat Protocol",
  description: "JSON-RPC 2.0 protocol for ESP32 Thermostat",
  definitions: {
    ThermostatMessage: zodToJsonSchema(ThermostatMessageSchema, {
      name: "ThermostatMessage",
      $refStrategy: "none",
    }),
    ThermostatState: zodToJsonSchema(ThermostatStateSchema, {
      name: "ThermostatState",
      $refStrategy: "none",
    }),
    SetTargetTempParams: zodToJsonSchema(SetTargetTempParamsSchema, {
      name: "SetTargetTempParams",
      $refStrategy: "none",
    }),
    SetDeadbandParams: zodToJsonSchema(SetDeadbandParamsSchema, {
      name: "SetDeadbandParams",
      $refStrategy: "none",
    }),
  },
};

// Ensure dist directory exists
const distDir = join(import.meta.dir, "..", "dist");
mkdirSync(distDir, { recursive: true });

// Write schema
const schemaPath = join(distDir, "schema.json");
writeFileSync(schemaPath, JSON.stringify(schema, null, 2));

console.log(`✅ Generated JSON Schema: ${schemaPath}`);
