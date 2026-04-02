use crate::core::models::Device;

pub fn get_sample_devices() -> Vec<Device> {
    vec![
        Device::new("192.168.1.1".to_string())
            .with_port(80)
            .with_port(443)
            .with_hostname("router.local".to_string()),
        Device::new("192.168.1.10".to_string())
            .with_port(3000)
            .with_port(8080)
            .with_hostname("dev-machine".to_string()),
        Device::new("192.168.1.25".to_string())
            .with_port(22)
            .with_port(5432),
        Device::new("192.168.1.42".to_string())
            .with_port(80)
            .with_port(443)
            .with_hostname("web-server".to_string()),
        Device::new("192.168.1.100".to_string())
            .with_port(445)
            .with_port(139),
        Device::new("192.168.1.55".to_string())
            .with_port(8080)
            .with_hostname("mobile-hotspot".to_string()),
        Device::new("192.168.1.77".to_string())
            .with_port(5000)
            .with_port(5001),
    ]
}
