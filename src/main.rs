use btleplug::platform::{Manager, Adapter, Peripheral};
use btleplug::api::{Central, CentralEvent, Manager as _, Peripheral as _, ScanFilter};
use futures::StreamExt;


#[tokio::main()]
async fn main() -> anyhow::Result<()>{
    let manager = Manager::new().await?;
    let adapters = manager.adapters().await?;
    let central = adapters.into_iter().nth(0).unwrap();

    let joycon = get_joycon(&central).await?;
    joycon.connect().await?; // Service Discovery Error Occurs Here
    joycon.discover_services().await?;
    println!("Services: {:?}", joycon.services());
    Ok(())
}

async fn get_joycon(adapter:&Adapter) -> btleplug::Result<Peripheral> {
    let mut events = adapter.events().await?;
    adapter.start_scan(ScanFilter::default()).await?;
    println!("Started scanning\nPress the sync button on your Switch 2 controller to connect");
    while let Some(event) = events.next().await {
        match event {
            CentralEvent::DeviceDiscovered(id) => {
                let device = adapter.peripheral(&id).await?; // todo: Handle This Better Later
                if is_joycon(&device).await{
                    adapter.stop_scan().await?;
                    return Ok(device);
                }
            }
            _ => {}
        }        
    }
    unimplemented!()
}

const NINTENDO_MANUFACTURER_ID: u16 = 0x0553;
const NINTENDO_MANUFACTURER_PREFIX: [u8;4]=  [0x01, 0x00, 0x03, 0x7E];
async fn is_joycon(device: &Peripheral) -> bool {
    if let Ok(Some(properties)) = device.properties().await 
    && let Some(data) = properties.manufacturer_data.get(&NINTENDO_MANUFACTURER_ID)
    && data.starts_with(&NINTENDO_MANUFACTURER_PREFIX) {
        true
    } else {
        false
    }
}