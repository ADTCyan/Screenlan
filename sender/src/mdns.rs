use mdns_sd::{ServiceDaemon, ServiceInfo};

pub const MDNS_HOSTNAME: &str = "screenlan.local";

pub struct MdnsAdvertiser {
    daemon: ServiceDaemon,
    fullname: String,
}

impl MdnsAdvertiser {
    /// Registers `_http._tcp.local.` pointing `screenlan.local` to the host IP & port.
    pub fn start(ip: &str, port: u16) -> Result<Self, String> {
        let daemon = ServiceDaemon::new().map_err(|e| format!("mDNS daemon error: {e}"))?;
        let service_type = "_http._tcp.local.";
        let instance_name = "ScreenLAN";
        let host_name = format!("{MDNS_HOSTNAME}.");
        let properties = [("path", "/"), ("app", "ScreenLAN")];

        let info = ServiceInfo::new(
            service_type,
            instance_name,
            &host_name,
            ip,
            port,
            &properties[..],
        )
        .map_err(|e| format!("mDNS service info error: {e}"))?
        .enable_addr_auto();

        let fullname = info.get_fullname().to_string();
        daemon
            .register(info)
            .map_err(|e| format!("mDNS register error: {e}"))?;

        Ok(Self { daemon, fullname })
    }

    pub fn stop(self) {
        let _ = self.daemon.unregister(&self.fullname);
        let _ = self.daemon.shutdown();
    }
}
