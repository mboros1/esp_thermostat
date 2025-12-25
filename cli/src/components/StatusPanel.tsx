import React from "react";
import { Box, Text } from "ink";
import type { ThermostatState } from "@thermostat/protocol";

export default function StatusPanel({ state }: { state: ThermostatState }) {
  const heaterColor = state.heater_on ? "green" : "gray";
  const heaterSymbol = state.heater_on ? "●" : "○";

  return (
    <Box borderStyle="round" flexDirection="column" paddingX={2} paddingY={1}>
      <Text bold>Temperature Status</Text>
      <Box marginTop={1} flexDirection="column">
        <Box>
          <Text>Current:  </Text>
          <Text bold color="yellow">
            {state.current_temp.toFixed(1)}°C
          </Text>
          <Text dimColor>
            {" "}
            ({((state.current_temp * 9) / 5 + 32).toFixed(1)}°F)
          </Text>
        </Box>
        <Box>
          <Text>Target:   </Text>
          <Text bold color="cyan">
            {state.target_temp.toFixed(1)}°C
          </Text>
          <Text dimColor>
            {" "}
            ({((state.target_temp * 9) / 5 + 32).toFixed(1)}°F)
          </Text>
        </Box>
        <Box marginTop={1}>
          <Text>Heater:   </Text>
          <Text color={heaterColor} bold>
            {heaterSymbol} {state.heater_on ? "ON" : "OFF"}
          </Text>
        </Box>
        <Box marginTop={1}>
          <Text>Deadband: </Text>
          <Text>
            -{state.lower_deadband.toFixed(1)}°C / +
            {state.upper_deadband.toFixed(1)}°C
          </Text>
        </Box>
      </Box>
    </Box>
  );
}
