import React from "react";
import { Box, Text } from "ink";

export default function TempGraph({
  history,
  targetTemp,
  lowerDeadband,
  upperDeadband,
}: {
  history: number[];
  targetTemp: number;
  lowerDeadband: number;
  upperDeadband: number;
}) {
  if (history.length < 2) {
    return (
      <Box borderStyle="round" paddingX={2} paddingY={1}>
        <Text dimColor>Collecting temperature data...</Text>
      </Box>
    );
  }

  const lowerThreshold = targetTemp - lowerDeadband;
  const upperThreshold = targetTemp + upperDeadband;

  const min = Math.min(...history, lowerThreshold) - 1;
  const max = Math.max(...history, upperThreshold) + 1;
  const range = max - min;

  const sparkline = history
    .slice(-60)
    .map((temp) => {
      const normalized = (temp - min) / range;
      const bars = ["▁", "▂", "▃", "▄", "▅", "▆", "▇", "█"];
      const index = Math.min(
        bars.length - 1,
        Math.floor(normalized * bars.length)
      );
      return bars[index];
    })
    .join("");

  return (
    <Box borderStyle="round" flexDirection="column" paddingX={2} paddingY={1}>
      <Text bold>Temperature History (60s)</Text>
      <Box marginTop={1}>
        <Text color="cyan">{sparkline}</Text>
      </Box>
      <Box>
        <Text dimColor>
          Range: {min.toFixed(1)}°C - {max.toFixed(1)}°C
        </Text>
      </Box>
      <Box>
        <Text dimColor>
          Deadband: {lowerThreshold.toFixed(1)}°C to{" "}
          {upperThreshold.toFixed(1)}°C
        </Text>
      </Box>
    </Box>
  );
}
