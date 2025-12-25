# ESP32 Thermostat

An ESP32-C3 based thermostat with hysteresis control and a Terminal UI for monitoring and control.

## Architecture

The project consists of three packages:

- **protocol/** - Zod schemas defining the JSON-RPC 2.0 protocol (source of truth)
- **cli/** - Bun-based Terminal UI client using Ink React
- **firmware/** - Rust firmware for ESP32-C3

## Protocol

The system uses JSON-RPC 2.0 over TCP (port 8080) for communication:

**Requests (CLI → Firmware):**
- `set_target_temp` - Set target temperature (10-35°C)
- `set_deadband` - Configure hysteresis deadband (0-5°C for each threshold)
- `get_config` - Get current configuration

**Notifications (Firmware → CLI):**
- `state_update` - Periodic state updates (every 3 seconds) with:
  - Current/target temperature
  - Heater status
  - Deadband settings
  - System info (uptime, heap, WiFi RSSI)

## Control Strategy

The firmware uses **hysteresis (bang-bang) control** instead of PID:

- Heater turns **ON** when: `temp < (target - lower_deadband)`
- Heater turns **OFF** when: `temp > (target + upper_deadband)`
- Maintains state in the hysteresis zone to prevent rapid cycling

## Getting Started

### Prerequisites

- Bun (for CLI)
- Rust with ESP32-C3 toolchain
- ESP32-C3 board
- DS18B20 temperature sensor (for production)

### Setup

1. **Install dependencies:**
   ```bash
   bun install
   ```

2. **Configure WiFi:**
   ```bash
   cp .env.example .env
   # Edit .env with your WiFi credentials
   ```

3. **Build protocol schemas:**
   ```bash
   cd protocol && bun run build
   ```

4. **Configure mDNS (for ESP-IDF v5+):**

   The `idf_component.yml` file is already configured to automatically download the mDNS component. On first build, you'll see:
   ```
   Downloading espressif/mdns@1.8.2
   ```

   If you encounter mDNS-related build errors, ensure your `.cargo/config.toml` includes:
   ```toml
   rustflags = [
       "--cfg", "espidf_time64",
       "--cfg", "esp_idf_comp_mdns_enabled",
   ]
   ```

5. **Build firmware:**
   ```bash
   cd firmware
   cargo clean  # Clean build on first time after adding mDNS
   cargo build --release
   ```

6. **Flash firmware:**
   ```bash
   cargo run --release
   ```

7. **Run CLI:**
   ```bash
   cd cli
   bun run dev esp32-thermostat.local 8080
   # or use IP address if mDNS doesn't work
   ```

## CLI Controls

- **+/-** - Increase/decrease target temperature
- **d/D** - Decrease/increase deadband
- **q** - Quit

## Testing

### Protocol Tests (CLI-side)

Validates that Zod schemas correctly parse JSON-RPC messages:

```bash
cd cli
bun run test
```

Tests include:
- Request/response parsing
- Validation rules (temperature/deadband ranges)
- Roundtrip serialization
- Support for string/number IDs

### Unit Tests (Firmware-side)

The hysteresis controller includes comprehensive unit tests in `firmware/src/lib.rs`.

**Note:** Full firmware tests require ESP32 hardware. For development, the CLI-side protocol tests validate that the JSON schema is correctly implemented on both sides.

## Troubleshooting

### mDNS Not Working (ESP-IDF v5.0+)

**Symptom:** Build errors like `cannot find mdns in esp_idf_svc` or `esp32-thermostat.local` doesn't resolve.

**Cause:** ESP-IDF v5.0+ moved mDNS to a separate component that needs to be explicitly added.

**Solution:**

1. **Verify `idf_component.yml` exists** in `firmware/` directory:
   ```yaml
   dependencies:
     espressif/mdns: "^1.8.2"
   ```

2. **Check `.cargo/config.toml`** includes the mdns flag:
   ```toml
   rustflags = [
       "--cfg", "espidf_time64",
       "--cfg", "esp_idf_comp_mdns_enabled",
   ]
   ```

3. **Clean and rebuild:**
   ```bash
   cd firmware
   cargo clean
   cargo build
   ```

   On first build, you should see:
   ```
   Downloading espressif/mdns@1.8.2
   Extracting espressif/mdns@1.8.2
   ```

4. **Verify mDNS is running** - Check serial output for:
   ```
   mDNS started: esp32-thermostat.local
   ```

5. **Test from host machine:**
   ```bash
   # macOS/Linux
   ping esp32-thermostat.local

   # Or browse services
   dns-sd -B _thermostat._tcp
   avahi-browse -rt _tcp  # Linux
   ```

**Workaround:** If mDNS still doesn't work, connect using the IP address shown in the serial console instead of the hostname.

### Cannot Connect to Device

1. Check the IP address in serial monitor output
2. Ensure device and computer are on the same network
3. Try connecting with IP instead of hostname: `bun run dev 192.168.1.x 8080`
4. Verify firewall isn't blocking port 8080

## Service Discovery

The firmware advertises itself via mDNS as `esp32-thermostat.local` on the `_thermostat._tcp` service.

## Hardware

### Connections

- **GPIO4** - Relay control output (active high)
- **GPIO10** - OneWire for DS18B20 (TODO: not yet implemented)

### Current Status

The firmware currently uses **simulated temperature readings** for testing. DS18B20 OneWire integration is planned but not yet implemented.

## Development

### Project Structure

```
.
├── protocol/           # Zod schemas (source of truth)
│   ├── src/
│   │   ├── schema.ts   # Protocol definitions
│   │   └── generate-schema.ts
│   └── dist/
│       └── schema.json # Generated JSON Schema
├── cli/                # Terminal UI client
│   └── src/
│       ├── client.ts   # TCP JSON-RPC client
│       ├── components/ # Ink React components
│       └── index.tsx   # Entry point
└── firmware/           # ESP32-C3 firmware
    ├── idf_component.yml  # ESP-IDF component dependencies (mDNS)
    ├── .cargo/
    │   └── config.toml    # ESP32-C3 target config
    └── src/
        ├── main.rs     # Main entry, WiFi, TCP server
        ├── protocol.rs # Serde types matching Zod schemas
        └── lib.rs      # Hysteresis controller
```

### Adding New Protocol Methods

1. Update Zod schemas in `protocol/src/schema.ts`
2. Regenerate JSON Schema: `cd protocol && bun run build`
3. Update Rust types in `firmware/src/protocol.rs`
4. Update CLI client in `cli/src/client.ts`
5. Run protocol tests: `cd cli && bun run test`

## Roadmap

- [x] JSON-RPC 2.0 protocol with Zod validation
- [x] Hysteresis controller implementation
- [x] TCP server with periodic state updates
- [x] Terminal UI with real-time updates
- [x] mDNS service discovery
- [x] Integration tests
- [ ] DS18B20 OneWire temperature sensor integration
- [ ] WiFi RSSI reporting
- [ ] Persistent configuration storage
- [ ] OTA firmware updates

## License

MIT
