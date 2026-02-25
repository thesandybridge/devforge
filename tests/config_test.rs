use devforge::Config;

#[test]
fn parse_minimal_config() {
    let toml = r#"
env_files = [".env"]
required_tools = ["docker", "cargo"]

[docker]

[dev]
"#;
    let config: Config = toml::from_str(toml).unwrap();
    assert_eq!(config.env_files, vec![".env"]);
    assert_eq!(config.required_tools, vec!["docker", "cargo"]);
    assert!(config.docker.health_checks.is_empty());
    assert!(config.dev.hooks.is_empty());
    assert!(config.commands.is_empty());
}

#[test]
fn parse_full_config() {
    let toml = r#"
env_files = [".env", "web/.env.local"]
required_tools = ["docker", "cargo", "node", "npm", "mprocs"]

[docker]
compose_file = "docker-compose.yml"

[[docker.health_checks]]
name = "postgres"
cmd = ["docker", "compose", "exec", "-T", "postgres", "pg_isready", "-U", "myuser"]
timeout = 30

[[docker.health_checks]]
name = "minio"
url = "http://localhost:9000/minio/health/live"
timeout = 15

[dev]
mprocs_config = "mprocs.yaml"

[[dev.hooks]]
cmd = "npm install"
cwd = "web"

[dev.hooks.condition]
missing = "web/node_modules"

[[commands]]
name = "migrate"
cmd = ["cargo", "run", "--release", "--package", "my-api", "--", "migrate"]
description = "Run database migrations"
docker = true

[[commands]]
name = "lint"
cmd = ["cargo", "clippy", "--workspace"]
description = "Run lints"
docker = false
"#;
    let config: Config = toml::from_str(toml).unwrap();
    assert_eq!(config.env_files.len(), 2);
    assert_eq!(config.docker.compose_file, "docker-compose.yml");
    assert_eq!(config.docker.health_checks.len(), 2);

    let pg = &config.docker.health_checks[0];
    assert_eq!(pg.name, "postgres");
    assert!(pg.cmd.is_some());
    assert_eq!(pg.timeout, 30);

    let minio = &config.docker.health_checks[1];
    assert_eq!(minio.name, "minio");
    assert!(minio.url.is_some());
    assert_eq!(minio.timeout, 15);

    assert_eq!(config.dev.mprocs_config, "mprocs.yaml");
    assert_eq!(config.dev.hooks.len(), 1);
    assert_eq!(config.dev.hooks[0].cwd.as_deref(), Some("web"));
    assert_eq!(
        config.dev.hooks[0]
            .condition
            .as_ref()
            .unwrap()
            .missing
            .as_deref(),
        Some("web/node_modules")
    );

    assert_eq!(config.commands.len(), 2);
    assert_eq!(config.commands[0].name, "migrate");
    assert!(config.commands[0].docker);
    assert!(!config.commands[1].docker);
}

#[test]
fn parse_empty_config() {
    let config = Config::load("").unwrap();
    assert!(config.env_files.is_empty());
    assert!(config.required_tools.is_empty());
    assert_eq!(config.docker.compose_file, "docker-compose.yml");
    assert_eq!(config.dev.mprocs_config, "mprocs.yaml");
    assert!(config.commands.is_empty());
}
