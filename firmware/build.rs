fn main() {
    // Load .env from workspace root
    let env_path = std::path::Path::new("../.env");
    if env_path.exists() {
        if let Err(e) = dotenvy::from_path(env_path) {
            println!("cargo:warning=Failed to load .env: {}", e);
        }
    } else {
        println!("cargo:warning=.env file not found at workspace root");
    }

    // Pass WiFi credentials as compile-time env vars
    if let Ok(ssid) = std::env::var("WIFI_SSID") {
        println!("cargo:rustc-env=WIFI_SSID={}", ssid);
        println!("cargo:warning=Using WIFI_SSID: {}", ssid);
    } else {
        println!("cargo:warning=WIFI_SSID not found in .env");
    }

    if let Ok(pass) = std::env::var("WIFI_PASS") {
        println!("cargo:rustc-env=WIFI_PASS={}", pass);
        println!("cargo:warning=WiFi password loaded from .env");
    } else {
        println!("cargo:warning=WIFI_PASS not found in .env");
    }

    embuild::espidf::sysenv::output();
}
