use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use std::net::{TcpListener, TcpStream};
use std::io::{Read, Write};
use std::thread;

use esp_idf_svc::eventloop::EspSystemEventLoop;
use esp_idf_svc::hal::{delay::FreeRtos, gpio::PinDriver, onewire::{OWAddress, OWCommand, OWDriver}, peripherals::Peripherals};
#[cfg(all(feature = "alloc", any(esp_idf_comp_mdns_enabled, esp_idf_comp_espressif__mdns_enabled)))]
use esp_idf_svc::mdns::EspMdns;
use esp_idf_svc::wifi::{AuthMethod, BlockingWifi, ClientConfiguration, EspWifi};
use esp_idf_svc::sys as esp_idf_sys;

mod protocol;
use protocol::*;

const MDNS_HOSTNAME: &str = "esp32-thermostat";
const TCP_PORT: u16 = 8080;

// Shared state between control loop and TCP server
#[derive(Clone)]
struct SharedState {
    state: Arc<Mutex<ThermostatState>>,
    target_temp: Arc<Mutex<f32>>,
    lower_deadband: Arc<Mutex<f32>>,
    upper_deadband: Arc<Mutex<f32>>,
}

impl SharedState {
    fn new() -> Self {
        Self {
            state: Arc::new(Mutex::new(ThermostatState {
                current_temp: 0.0,
                target_temp: 20.0,
                heater_on: false,
                lower_deadband: 0.5,
                upper_deadband: 0.5,
                uptime_secs: 0,
                heap_free: 0,
                heap_total: 0,
                wifi_rssi: 0,
            })),
            target_temp: Arc::new(Mutex::new(20.0)),
            lower_deadband: Arc::new(Mutex::new(0.5)),
            upper_deadband: Arc::new(Mutex::new(0.5)),
        }
    }

    fn update_state<F>(&self, f: F)
    where
        F: FnOnce(&mut ThermostatState),
    {
        let mut state = self.state.lock().unwrap();
        f(&mut state);
    }

    fn get_state(&self) -> ThermostatState {
        self.state.lock().unwrap().clone()
    }

    fn set_target_temp(&self, temp: f32) {
        *self.target_temp.lock().unwrap() = temp.clamp(10.0, 35.0);
    }

    fn get_target_temp(&self) -> f32 {
        *self.target_temp.lock().unwrap()
    }

    fn set_deadband(&self, lower: f32, upper: f32) {
        *self.lower_deadband.lock().unwrap() = lower.clamp(0.0, 5.0);
        *self.upper_deadband.lock().unwrap() = upper.clamp(0.0, 5.0);
    }

    fn get_deadband(&self) -> (f32, f32) {
        (
            *self.lower_deadband.lock().unwrap(),
            *self.upper_deadband.lock().unwrap(),
        )
    }
}

fn main() -> anyhow::Result<()> {
    esp_idf_svc::sys::link_patches();
    esp_idf_svc::log::EspLogger::initialize_default();

    log::info!("Starting ESP32 Thermostat");

    let peripherals = Peripherals::take()?;
    let sys_loop = EspSystemEventLoop::take()?;

    // WiFi credentials from .env (injected at build time)
    let ssid = env!("WIFI_SSID");
    let pass = env!("WIFI_PASS");

    log::info!("Connecting to WiFi: {}", ssid);

    // Extract GPIO pins and RMT channel before setting up WiFi
    let relay_pin = peripherals.pins.gpio4;
    let onewire_pin = peripherals.pins.gpio5;
    let rmt_channel = peripherals.rmt.channel0;

    let _wifi = setup_wifi(ssid, pass, peripherals.modem, sys_loop.clone())?;

    // Set up mDNS (if available)
    #[cfg(all(feature = "alloc", any(esp_idf_comp_mdns_enabled, esp_idf_comp_espressif__mdns_enabled)))]
    setup_mdns()?;
    #[cfg(not(all(feature = "alloc", any(esp_idf_comp_mdns_enabled, esp_idf_comp_espressif__mdns_enabled))))]
    log::warn!("mDNS not available - service discovery disabled");

    // Initialize shared state
    let shared_state = SharedState::new();

    // Spawn TCP server thread
    let server_state = shared_state.clone();
    thread::Builder::new()
        .stack_size(8192)
        .spawn(move || {
            if let Err(e) = run_tcp_server(server_state) {
                log::error!("TCP server error: {:?}", e);
            }
        })?;

    // Run control loop in main thread
    run_control_loop(shared_state, relay_pin, onewire_pin, rmt_channel)?;

    Ok(())
}

#[cfg(all(feature = "alloc", any(esp_idf_comp_mdns_enabled, esp_idf_comp_espressif__mdns_enabled)))]
fn setup_mdns() -> anyhow::Result<()> {
    let mut mdns = EspMdns::take()?;
    mdns.set_hostname(MDNS_HOSTNAME)?;
    mdns.set_instance_name("ESP32 Thermostat")?;

    mdns.add_service(
        Some(MDNS_HOSTNAME),
        "_thermostat",
        "_tcp",
        TCP_PORT,
        &[("version", "1.0")],
    )?;

    log::info!("mDNS started: {}.local", MDNS_HOSTNAME);
    Ok(())
}

fn run_tcp_server(shared_state: SharedState) -> anyhow::Result<()> {
    let listener = TcpListener::bind(format!("0.0.0.0:{}", TCP_PORT))?;
    log::info!("TCP server listening on port {}", TCP_PORT);

    for stream in listener.incoming() {
        match stream {
            Ok(stream) => {
                let state = shared_state.clone();

                // Spawn handler for each client
                thread::Builder::new()
                    .stack_size(6144)
                    .spawn(move || {
                        handle_client(stream, state);
                    })
                    .ok();
            }
            Err(e) => {
                log::error!("Connection failed: {:?}", e);
            }
        }
    }

    Ok(())
}

fn handle_client(stream: TcpStream, state: SharedState) {
    log::info!("Client connected: {:?}", stream.peer_addr());

    // Wrap stream in Arc<Mutex<>> since ESP32 doesn't support try_clone()
    let stream = Arc::new(Mutex::new(stream));
    let stream_clone = stream.clone();
    let update_state = state.clone();

    // Immediately send current state
    {
        let current_state = state.get_state();
        let mut stream_lock = stream.lock().unwrap();
        if let Err(e) = send_state_update(&mut *stream_lock, &current_state) {
            log::error!("Failed to send initial state: {:?}", e);
            return;
        }
    }

    // Start background thread to send periodic updates
    let thread_result = thread::Builder::new()
        .stack_size(4096)
        .spawn(move || {
            log::info!("Periodic update thread started");
            loop {
                thread::sleep(Duration::from_secs(3));
                let current_state = update_state.get_state();

                let mut stream_lock = match stream_clone.lock() {
                    Ok(lock) => lock,
                    Err(e) => {
                        log::error!("Failed to lock stream: {:?}", e);
                        break;
                    }
                };

                match send_state_update(&mut *stream_lock, &current_state) {
                    Ok(_) => log::info!("Sent state update to client"),
                    Err(e) => {
                        log::error!("Failed to send state update: {:?}", e);
                        break;
                    }
                }
            }
            log::info!("Periodic update thread exiting");
        });

    if let Err(e) = thread_result {
        log::error!("Failed to spawn update thread: {:?}", e);
    }

    // Set read timeout to avoid blocking indefinitely
    {
        let stream_lock = stream.lock().unwrap();
        stream_lock
            .set_read_timeout(Some(Duration::from_millis(500)))
            .ok();
    }

    // Handle incoming messages
    let mut line = String::new();
    loop {
        let mut buffer = [0u8; 256];

        // Read from stream with timeout (releases lock between reads)
        let n = {
            let mut stream_lock = stream.lock().unwrap();
            match stream_lock.read(&mut buffer) {
                Ok(0) => break, // EOF
                Ok(n) => n,
                Err(ref e) if e.kind() == std::io::ErrorKind::WouldBlock
                    || e.kind() == std::io::ErrorKind::TimedOut =>
                {
                    0 // Timeout - continue to release lock
                }
                Err(e) => {
                    log::error!("Read error: {:?}", e);
                    break;
                }
            }
        }; // Lock released here

        if n == 0 {
            // No data received, sleep briefly then retry
            FreeRtos::delay_ms(100);
            continue;
        }

        // Process received data
        if let Ok(s) = std::str::from_utf8(&buffer[..n]) {
            line.push_str(s);

            // Process complete lines
            while let Some(pos) = line.find('\n') {
                let msg = line[..pos].trim().to_string();
                line = line[pos + 1..].to_string();

                if !msg.is_empty() {
                    let mut stream_lock = stream.lock().unwrap();
                    if let Err(e) = handle_message(&mut *stream_lock, &msg, &state) {
                        log::error!("Error handling message: {:?}", e);
                    }
                }
            }
        }
    }

    log::info!("Client disconnected");
}

fn handle_message(
    stream: &mut TcpStream,
    line: &str,
    state: &SharedState,
) -> anyhow::Result<()> {
    let request: ThermostatRequest = serde_json::from_str(line.trim())?;

    match request {
        ThermostatRequest::SetTargetTemp { params, id, .. } => {
            log::info!("Setting target temperature to: {}°C", params.temp);
            state.set_target_temp(params.temp);

            let response = JsonRpcSuccess::new(id);
            send_json(stream, &response)?;
        }
        ThermostatRequest::SetDeadband { params, id, .. } => {
            log::info!(
                "Setting deadband: lower={}°C, upper={}°C",
                params.lower_deadband,
                params.upper_deadband
            );
            state.set_deadband(params.lower_deadband, params.upper_deadband);

            let response = JsonRpcSuccess::new(id);
            send_json(stream, &response)?;
        }
        ThermostatRequest::GetConfig { id, .. } => {
            let response = JsonRpcSuccess::new(id);
            send_json(stream, &response)?;
        }
    }

    Ok(())
}

fn send_state_update(stream: &mut TcpStream, state: &ThermostatState) -> anyhow::Result<()> {
    let notification = StateUpdateNotification::new(state.clone());
    send_json(stream, &notification)
}

fn send_json<T: serde::Serialize>(stream: &mut TcpStream, value: &T) -> anyhow::Result<()> {
    let json = serde_json::to_string(value)?;
    stream.write_all(json.as_bytes())?;
    stream.write_all(b"\n")?;
    stream.flush()?;
    Ok(())
}

fn run_control_loop(
    shared_state: SharedState,
    relay_pin: esp_idf_svc::hal::gpio::Gpio4,
    onewire_pin: esp_idf_svc::hal::gpio::Gpio5,
    rmt_channel: esp_idf_svc::hal::rmt::CHANNEL0,
) -> anyhow::Result<()> {
    use firmware::HysteresisController;

    let (lower, upper) = shared_state.get_deadband();
    let mut controller = HysteresisController::new(lower, upper);

    // GPIO setup
    let mut relay_output = PinDriver::output(relay_pin)?;

    // DS18B20 OneWire setup - use RMT channel 0
    let mut onewire_bus = OWDriver::new(onewire_pin, rmt_channel)?;

    // Search for DS18B20 device
    let device = match onewire_bus.search()?.next() {
        Some(Ok(dev)) => {
            log::info!(
                "Found DS18B20 device: {:?}, family code = {}",
                dev,
                dev.family_code()
            );
            dev
        }
        Some(Err(err)) => {
            log::error!("Error occurred searching for device: {:?}", err);
            anyhow::bail!("Failed to search OneWire devices");
        }
        None => {
            log::error!("No DS18B20 device found on OneWire bus");
            anyhow::bail!("No DS18B20 sensor detected");
        }
    };

    let start_time = Instant::now();

    loop {
        // Read temperature from DS18B20
        ds18b20_trigger_temp_conversion(&device, &onewire_bus)?;
        let current_temp = ds18b20_get_temperature(&device, &onewire_bus)?;

        // Get target temperature and deadband
        let target_temp = shared_state.get_target_temp();
        let (lower_deadband, upper_deadband) = shared_state.get_deadband();

        // Update controller deadband if changed
        controller.set_deadband(lower_deadband, upper_deadband);

        // Hysteresis control
        let heater_on = controller.update(target_temp, current_temp);

        // Control relay
        if heater_on {
            relay_output.set_high()?;
        } else {
            relay_output.set_low()?;
        }

        // Get system info
        let uptime_secs = start_time.elapsed().as_secs() as u32;
        let heap_free = unsafe { esp_idf_sys::esp_get_free_heap_size() };
        let heap_total = 320 * 1024; // ESP32-C3 has 400KB RAM, ~320KB available to heap

        // Update shared state
        shared_state.update_state(|state| {
            state.current_temp = current_temp;
            state.target_temp = target_temp;
            state.heater_on = heater_on;
            state.lower_deadband = lower_deadband;
            state.upper_deadband = upper_deadband;
            state.uptime_secs = uptime_secs;
            state.heap_free = heap_free;
            state.heap_total = heap_total;
            state.wifi_rssi = -55; // TODO: Get actual RSSI
        });

        log::info!(
            "Temp: {:.1}°C | Target: {:.1}°C | Heater: {}",
            current_temp,
            target_temp,
            if heater_on { "ON" } else { "OFF" }
        );

        FreeRtos::delay_ms(3000);
    }
}

fn setup_wifi(
    ssid: &str,
    pass: &str,
    modem: impl esp_idf_svc::hal::peripheral::Peripheral<P = esp_idf_svc::hal::modem::Modem> + 'static,
    sysloop: EspSystemEventLoop,
) -> anyhow::Result<Box<EspWifi<'static>>> {
    let mut auth_method = AuthMethod::WPA2Personal;
    if ssid.is_empty() {
        anyhow::bail!("Missing WiFi SSID");
    }
    if pass.is_empty() {
        auth_method = AuthMethod::None;
        log::info!("WiFi password is empty");
    }

    let nvs = esp_idf_svc::nvs::EspDefaultNvsPartition::take()?;
    let mut esp_wifi = EspWifi::new(modem, sysloop.clone(), Some(nvs))?;
    let mut wifi = BlockingWifi::wrap(&mut esp_wifi, sysloop)?;

    wifi.set_configuration(&esp_idf_svc::wifi::Configuration::Client(
        ClientConfiguration::default(),
    ))?;

    log::info!("Starting WiFi...");
    wifi.start()?;

    log::info!("Scanning for networks...");
    let ap_infos = wifi.scan()?;
    let ours = ap_infos.into_iter().find(|a| a.ssid == ssid);

    let channel = if let Some(ours) = ours {
        log::info!("Found AP {} on channel {}", ssid, ours.channel);
        Some(ours.channel)
    } else {
        log::info!("AP {} not found during scan", ssid);
        None
    };

    wifi.set_configuration(&esp_idf_svc::wifi::Configuration::Client(
        ClientConfiguration {
            ssid: ssid.try_into().expect("Invalid SSID"),
            password: pass.try_into().expect("Invalid password"),
            channel,
            auth_method,
            ..Default::default()
        },
    ))?;

    log::info!("Connecting to WiFi...");
    wifi.connect()?;

    log::info!("Waiting for DHCP...");
    wifi.wait_netif_up()?;

    let ip_info = wifi.wifi().sta_netif().get_ip_info()?;
    log::info!("WiFi connected! IP: {:?}", ip_info);

    Ok(Box::new(esp_wifi))
}

// DS18B20 Temperature Sensor Functions
#[allow(dead_code)]
#[repr(u8)]
enum Ds18b20Command {
    ConvertTemp = 0x44,
    WriteScratch = 0x4E,
    ReadScratch = 0xBE,
}

fn ds18b20_send_command(addr: &OWAddress, bus: &OWDriver, cmd: u8) -> Result<(), esp_idf_sys::EspError> {
    let mut buf = [0; 10];
    buf[0] = OWCommand::MatchRom as u8;
    let addr_bytes = addr.address().to_le_bytes();
    buf[1..9].copy_from_slice(&addr_bytes);
    buf[9] = cmd;

    bus.write(&buf)
}

fn ds18b20_trigger_temp_conversion(addr: &OWAddress, bus: &OWDriver) -> Result<(), esp_idf_sys::EspError> {
    // Reset bus and check if the DS18B20 is present
    bus.reset()?;

    ds18b20_send_command(addr, bus, Ds18b20Command::ConvertTemp as u8)?;

    // Delay for temp conversion (assume max resolution: 12-bits)
    std::thread::sleep(Duration::from_millis(800));

    Ok(())
}

fn ds18b20_get_temperature(addr: &OWAddress, bus: &OWDriver) -> Result<f32, esp_idf_sys::EspError> {
    bus.reset()?;

    ds18b20_send_command(addr, bus, Ds18b20Command::ReadScratch as u8)?;

    let mut buf = [0u8; 9];
    bus.read(&mut buf)?;
    let lsb = buf[0];
    let msb = buf[1];

    let temp_raw: u16 = (u16::from(msb) << 8) | u16::from(lsb);

    Ok(f32::from(temp_raw) / 16.0)
}
