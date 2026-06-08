use esp_idf_svc::eventloop::EspSystemEventLoop;
use esp_idf_svc::hal::gpio::PinDriver;
use esp_idf_svc::hal::peripherals::Peripherals;
use esp_idf_svc::http::server::{Configuration, EspHttpServer};
use esp_idf_svc::nvs::EspDefaultNvsPartition;
use esp_idf_svc::wifi::{AuthMethod, ClientConfiguration, Configuration as WifiConfig, EspWifi};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

const WIFI_SSID: &str = "";
const WIFI_PASSWORD: &str = "";

fn main() -> anyhow::Result<()> {
    esp_idf_svc::sys::link_patches();

    let peripherals = Peripherals::take()?;
    let sys_loop = EspSystemEventLoop::take()?;
    let nvs = EspDefaultNvsPartition::take()?;

    let led_pin = PinDriver::output(peripherals.pins.gpio8)?;
    let led_shared = Arc::new(Mutex::new(led_pin));

    let mut wifi = EspWifi::new(peripherals.modem, sys_loop, Some(nvs))?;

    let ssid = WIFI_SSID.try_into()?;
    let password = WIFI_PASSWORD.try_into()?;

    wifi.set_configuration(&WifiConfig::Client(ClientConfiguration {
        ssid,
        password,
        auth_method: AuthMethod::WPA2Personal,
        ..Default::default()
    }))?;

    wifi.start()?;
    wifi.connect()?;

    let mut server = EspHttpServer::new(&Configuration::default())?;

    server.fn_handler(
        "/",
        esp_idf_svc::http::Method::Get,
        move |req| -> anyhow::Result<()> {
            let mut led = led_shared.lock().unwrap();

            let status: &str;
            if led.is_set_high() {
                led.set_low()?;
                status = "on";
            } else {
                led.set_high()?;
                status = "off";
            }

            let mut response = req.into_ok_response()?;
            response.write(format!("<h1>LED: {status}</h1>").as_bytes())?;
            Ok(())
        },
    )?;

    loop {
        thread::sleep(Duration::from_secs(1));
    }
}
