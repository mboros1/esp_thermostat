import React from "react";
import { Box, Text } from "ink";
import type { ThermostatState } from "@thermostat/protocol";

export default function SystemInfo({ state }: { state: ThermostatState }) {
  const heapPercent = (state.heap_free / state.heap_total) * 100;
  const uptime = formatUptime(state.uptime_secs);
  const signalBars = getSignalBars(state.wifi_rssi);

  return (
    <Box borderStyle="round" flexDirection="column" paddingX={2} paddingY={1}>
      <Text bold>System Info</Text>
      <Box marginTop={1} flexDirection="column">
        <Box>
          <Text>Uptime:   </Text>
          <Text color="green">{uptime}</Text>
        </Box>
        <Box>
          <Text>Heap:     </Text>
          <Text>
            {(state.heap_free / 1024).toFixed(1)} KB /{" "}
            {(state.heap_total / 1024).toFixed(1)} KB
          </Text>
          <Text dimColor> ({heapPercent.toFixed(0)}% free)</Text>
        </Box>
        <Box>
          <Text>WiFi:     </Text>
          <Text>
            {state.wifi_rssi} dBm {signalBars}
          </Text>
        </Box>
      </Box>
    </Box>
  );
}

function formatUptime(seconds: number): string {
  const hours = Math.floor(seconds / 3600);
  const mins = Math.floor((seconds % 3600) / 60);
  const secs = seconds % 60;
  return `${String(hours).padStart(2, "0")}:${String(mins).padStart(
    2,
    "0"
  )}:${String(secs).padStart(2, "0")}`;
}

function getSignalBars(rssi: number): string {
  if (rssi >= -50) return "▂▄▆█";
  if (rssi >= -60) return "▂▄▆░";
  if (rssi >= -70) return "▂▄░░";
  return "▂░░░";
}
