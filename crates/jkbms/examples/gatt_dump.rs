//! Read-only GATT inventory for bring-up. Connects, lists services and characteristics with their
//! properties, then disconnects. It never writes to the device.
//! Usage: cargo run -p jkbms --example gatt_dump -- C8:47:80:27:99:40

use btleplug::api::{BDAddr, Central, Manager as _, Peripheral as _, ScanFilter};
use btleplug::platform::Manager;
use std::str::FromStr;
use std::time::Duration;

#[tokio::main(flavor = "current_thread")]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let address = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "C8:47:80:27:99:40".into());
    let target = BDAddr::from_str(&address)?;
    let manager = Manager::new().await?;
    let adapter = manager
        .adapters()
        .await?
        .into_iter()
        .next()
        .ok_or("no Bluetooth adapter")?;
    adapter.start_scan(ScanFilter::default()).await?;
    let peripheral = tokio::time::timeout(Duration::from_secs(15), async {
        loop {
            for candidate in adapter.peripherals().await? {
                if candidate
                    .properties()
                    .await?
                    .is_some_and(|p| p.address == target)
                {
                    return Ok::<_, btleplug::Error>(candidate);
                }
            }
            tokio::time::sleep(Duration::from_millis(250)).await;
        }
    })
    .await??;
    adapter.stop_scan().await?;
    tokio::time::timeout(Duration::from_secs(10), peripheral.connect()).await??;
    peripheral.discover_services().await?;
    for service in peripheral.services() {
        println!("service {}", service.uuid);
        for c in &service.characteristics {
            println!("  char {} props {:?}", c.uuid, c.properties);
        }
    }
    peripheral.disconnect().await?;
    Ok(())
}
