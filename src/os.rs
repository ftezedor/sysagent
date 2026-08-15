use once_cell::sync::Lazy; // or std::sync::LazyLock in Rust 1.80+
use serde::Serialize;  // Optional: for JSON serialization

#[derive(Debug, Clone, Serialize)]
pub struct Os {
    pub os_type: String,        // "Linux", "Windows", "macOS"
    pub distribution: String,   // "Ubuntu", "Debian", "Fedora"
    pub version: String,        // "22.04", "11", "14"
    pub codename: String,       // "jammy", "bullseye", etc.
    pub bitness: String,        // "64", "32"
    pub architecture: String,   // "x86_64", "arm64"
}

impl Os {
    pub fn new() -> Self {
        let info = os_info::get();
        
        // os_type() gives the OS family
        let os_type = info.os_type().to_string();
        
        // For Linux, get the distribution name
        let distribution = if cfg!(target_os = "linux") {
            // You might need to parse /etc/os-release for accurate distro name
            info.os_type().to_string()
        } else {
            info.os_type().to_string()
        };
        
        let version = info.version().to_string();
        let codename = info.codename().unwrap_or("Unknown").to_string();
        let bitness = info.bitness().to_string();
        let architecture = info.architecture()
            .unwrap_or("unknown")
            .to_string();

        Os {
            os_type,
            distribution,
            version,
            codename,
            bitness,
            architecture,
        }
    }

    pub fn get_info(&self) -> String {
        format!(
            "OS: {}\nDistribution: {}\nVersion: {}\nCodename: {}\nBitness: {}\nArchitecture: {}",
            self.os_type, self.distribution, self.version, self.codename, self.bitness, self.architecture
        )
    }
}

// Or implement Display for better formatting
impl std::fmt::Display for Os {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{} {} ({}) [{}]",
            self.distribution, self.version, self.architecture, self.bitness
        )
    }
}

// Static instance that initializes lazily
pub static OS: Lazy<Os> = Lazy::new(Os::new);