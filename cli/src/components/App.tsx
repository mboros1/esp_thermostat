import React, { useState, useEffect } from "react";
import { Box, Text, useInput, useApp } from "ink";
import Spinner from "ink-spinner";
import { ThermostatClient } from "../client.js";
import type { ThermostatState } from "@thermostat/protocol";
import StatusPanel from "./StatusPanel.js";
import SystemInfo from "./SystemInfo.js";
import TempGraph from "./TempGraph.js";

type AppProps = {
  host: string;
  port: number;
};

export default function App({ host, port }: AppProps) {
  const { exit } = useApp();
  const [connected, setConnected] = useState(false);
  const [state, setState] = useState<ThermostatState | null>(null);
  const [client, setClient] = useState<ThermostatClient | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [tempHistory, setTempHistory] = useState<number[]>([]);

  // Track pending changes for optimistic updates
  const [pendingTargetTemp, setPendingTargetTemp] = useState<number | null>(null);
  const [pendingDeadband, setPendingDeadband] = useState<{lower: number, upper: number} | null>(null);

  useEffect(() => {
    const c = new ThermostatClient(host, port);

    c.on("connected", () => {
      setConnected(true);
      setError(null);
    });

    c.on("state", (newState: ThermostatState) => {
      setState(newState);
      setTempHistory((prev) => [...prev.slice(-59), newState.current_temp]);
      // Clear pending values when server confirms changes
      setPendingTargetTemp(null);
      setPendingDeadband(null);
    });

    c.on("error", (err: Error) => {
      setError(err.message);
    });

    c.on("disconnected", () => {
      setConnected(false);
      setError("Disconnected from ESP32");
    });

    setClient(c);

    return () => {
      c.close();
    };
  }, [host, port]);

  useInput((input, key) => {
    if (input === "q" || (key.ctrl && input === "c")) {
      exit();
    }

    if (!client || !connected || !state) return;

    // Temperature controls - use pending value if available for optimistic updates
    if (input === "+") {
      const currentTemp = pendingTargetTemp ?? state.target_temp;
      const newTemp = Math.min(35, currentTemp + 0.5);
      setPendingTargetTemp(newTemp);
      client.setTargetTemp(newTemp).catch(console.error);
    }
    if (input === "-") {
      const currentTemp = pendingTargetTemp ?? state.target_temp;
      const newTemp = Math.max(10, currentTemp - 0.5);
      setPendingTargetTemp(newTemp);
      client.setTargetTemp(newTemp).catch(console.error);
    }
    if (input === "d") {
      const current = pendingDeadband ?? { lower: state.lower_deadband, upper: state.upper_deadband };
      const newLower = Math.min(5, current.lower + 0.1);
      const newUpper = Math.min(5, current.upper + 0.1);
      setPendingDeadband({ lower: newLower, upper: newUpper });
      client.setDeadband(newLower, newUpper).catch(console.error);
    }
    if (input === "D") {
      const current = pendingDeadband ?? { lower: state.lower_deadband, upper: state.upper_deadband };
      const newLower = Math.max(0, current.lower - 0.1);
      const newUpper = Math.max(0, current.upper - 0.1);
      setPendingDeadband({ lower: newLower, upper: newUpper });
      client.setDeadband(newLower, newUpper).catch(console.error);
    }
  });

  if (!connected) {
    return (
      <Box flexDirection="column" padding={1}>
        <Box>
          <Text>
            <Spinner type="dots" /> Connecting to {host}:{port}...
          </Text>
        </Box>
        {error && (
          <Box marginTop={1}>
            <Text color="red">Error: {error}</Text>
          </Box>
        )}
      </Box>
    );
  }

  if (!state) {
    return (
      <Box padding={1}>
        <Text>
          <Spinner type="dots" /> Waiting for data...
        </Text>
      </Box>
    );
  }

  // Create display state with pending values (optimistic updates)
  const displayState: ThermostatState = {
    ...state,
    target_temp: pendingTargetTemp ?? state.target_temp,
    lower_deadband: pendingDeadband?.lower ?? state.lower_deadband,
    upper_deadband: pendingDeadband?.upper ?? state.upper_deadband,
  };

  return (
    <Box flexDirection="column" padding={1}>
      <Box
        borderStyle="round"
        borderColor="cyan"
        flexDirection="column"
        paddingX={2}
        paddingY={1}
      >
        <Text bold color="cyan">
          ESP32 Thermostat Monitor
        </Text>
        <Text dimColor>
          {host}:{port}
        </Text>
      </Box>

      <Box marginTop={1}>
        <StatusPanel state={displayState} />
      </Box>

      <Box marginTop={1}>
        <TempGraph
          history={tempHistory}
          targetTemp={displayState.target_temp}
          lowerDeadband={displayState.lower_deadband}
          upperDeadband={displayState.upper_deadband}
        />
      </Box>

      <Box marginTop={1}>
        <SystemInfo state={state} />
      </Box>

      <Box marginTop={1} borderStyle="round" borderColor="gray" paddingX={2}>
        <Text dimColor>
          Controls: [+/-] Adjust temp | [d/D] Adjust deadband | [q] Quit
        </Text>
      </Box>
    </Box>
  );
}
