use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub struct Config {
    #[serde(default)]
    pub env_files: Vec<String>,

    #[serde(default)]
    pub required_tools: Vec<String>,

    #[serde(default)]
    pub docker: DockerConfig,

    #[serde(default)]
    pub dev: DevConfig,

    #[serde(default)]
    pub commands: Vec<CustomCommand>,
}

#[derive(Debug, Deserialize)]
pub struct DockerConfig {
    #[serde(default = "default_compose_file")]
    pub compose_file: String,

    #[serde(default)]
    pub health_checks: Vec<HealthCheck>,
}

impl Default for DockerConfig {
    fn default() -> Self {
        Self {
            compose_file: default_compose_file(),
            health_checks: Vec::new(),
        }
    }
}

fn default_compose_file() -> String {
    "docker-compose.yml".to_string()
}

#[derive(Debug, Deserialize)]
pub struct HealthCheck {
    pub name: String,

    #[serde(default)]
    pub cmd: Option<Vec<String>>,

    #[serde(default)]
    pub url: Option<String>,

    #[serde(default = "default_timeout")]
    pub timeout: u64,
}

fn default_timeout() -> u64 {
    30
}

#[derive(Debug, Deserialize)]
pub struct DevConfig {
    #[serde(default = "default_mprocs_config")]
    pub mprocs_config: String,

    #[serde(default)]
    pub hooks: Vec<Hook>,
}

impl Default for DevConfig {
    fn default() -> Self {
        Self {
            mprocs_config: default_mprocs_config(),
            hooks: Vec::new(),
        }
    }
}

fn default_mprocs_config() -> String {
    "mprocs.yaml".to_string()
}

#[derive(Debug, Deserialize)]
pub struct Hook {
    pub cmd: String,

    #[serde(default)]
    pub cwd: Option<String>,

    #[serde(default)]
    pub condition: Option<HookCondition>,
}

#[derive(Debug, Deserialize)]
pub struct HookCondition {
    #[serde(default)]
    pub missing: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct CustomCommand {
    pub name: String,
    pub cmd: Vec<String>,

    #[serde(default)]
    pub description: String,

    #[serde(default)]
    pub docker: bool,
}

impl Config {
    pub fn load(toml_str: &str) -> Result<Self, toml::de::Error> {
        toml::from_str(toml_str)
    }
}
