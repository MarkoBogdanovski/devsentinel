use crate::app::AppState;
use crate::core::models::Device;
use rand::seq::SliceRandom;
use rand::Rng;
use rand::SeedableRng;
use rand::rngs::StdRng;
use std::sync::Arc;
use std::time::Duration;
use tokio::time::interval;
use tracing::info;

pub async fn run_demo_scanner(state: Arc<AppState>) {
    info!("Starting demo network scanner - simulating device discovery");

    let ip_prefixes = vec!["192.168.1", "10.0.0", "172.16.0"];
    let hostnames = vec![
        ("router", vec![80, 443, 22]),
        ("desktop", vec![445, 3389]),
        ("laptop", vec![445]),
        ("printer", vec![80, 443, 9100]),
        ("phone", vec![80, 443]),
        ("server", vec![22, 80, 443, 3306, 5432]),
        ("nas", vec![80, 443, 445, 2049]),
        ("camera", vec![80, 443, 554]),
    ];

    let mut rng = StdRng::from_entropy();
    let mut ticker = interval(Duration::from_secs(2));
    let mut discovered = 0;
    let max_devices = rng.gen_range(3..8);

    while discovered < max_devices {
        ticker.tick().await;

        let prefix = ip_prefixes.choose(&mut rng).unwrap();
        let last_octet = rng.gen_range(2..254);
        let ip = format!("{}.{}.{}.{}", 
            prefix.split('.').nth(0).unwrap(),
            prefix.split('.').nth(1).unwrap(),
            prefix.split('.').nth(2).unwrap(),
            last_octet
        );

        let (hostname_base, ports) = hostnames.choose(&mut rng).unwrap();
        let hostname = format!("{}-{}", hostname_base, rng.gen_range(1..100));

        let mut device = Device::new(ip).with_hostname(hostname);
        for port in ports {
            device = device.with_port(*port);
        }

        info!("Demo scan discovered: {} with ports {:?}", device.ip, device.open_ports);
        state.add_device(device).await;
        discovered += 1;
    }

    info!("Demo network scan completed - discovered {} devices", discovered);
}
