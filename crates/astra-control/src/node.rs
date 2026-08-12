use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Node {
    pub id: String,
    pub role: String,
    pub authority: Vec<String>,
    pub transport: Transport,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Transport {
    pub tailscale: Option<String>,
    pub direct_ethernet: Option<String>,
}

impl Node {
    pub fn mac() -> Self {
        Self {
            id: "mac".into(),
            role: "development".into(),
            authority: vec![
                "repositories".into(),
                "architecture".into(),
                "git".into(),
                "github".into(),
                "integration".into(),
                "review".into(),
            ],
            transport: Transport {
                tailscale: Some("astra-mac".into()),
                direct_ethernet: Some("en0".into()),
            },
        }
    }

    pub fn victus() -> Self {
        Self {
            id: "victus".into(),
            role: "linux-compute".into(),
            authority: vec![
                "ubuntu".into(),
                "docker".into(),
                "ollama".into(),
                "services".into(),
                "gpu".into(),
                "networking".into(),
                "runtime-validation".into(),
            ],
            transport: Transport {
                tailscale: Some("astra-victus".into()),
                direct_ethernet: Some("enp1s0".into()),
            },
        }
    }
}
