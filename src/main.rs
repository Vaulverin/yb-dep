use std::path::PathBuf;
use tracing::metadata::LevelFilter;
use tracing_subscriber::FmtSubscriber;

mod config;
mod math;
mod notify;
mod price;
mod yb_client;
mod yb_dep;

#[tokio::main]
async fn main() {
    let cmd = clap::Command::new("yb-dep")
        .bin_name("yb-dep")
        .about("A tool to monitor YB pools and alert/deposit if it becomes unfilled.")
        .arg(
            clap::arg!(-c --config <CONFIG_PATH> "Path to the config file")
                .value_parser(clap::value_parser!(PathBuf))
                .required(true),
        );
    let matches = cmd.get_matches();
    let c_path = matches
        .get_one::<PathBuf>("config")
        .expect("Config file path is required");
    let config = config::Config::from_file(c_path);

    let level = config
        .log_level
        .parse::<LevelFilter>()
        .expect(format!("Invalid log level: {}", config.log_level).as_str());
    let subscriber = FmtSubscriber::builder().with_max_level(level).finish();

    tracing::subscriber::set_global_default(subscriber).expect("setting default subscriber failed");

    yb_dep::run(config).await;
}
