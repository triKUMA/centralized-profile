use color_eyre::Result;
use tracing_subscriber::layer::SubscriberExt;

pub fn get_subscriber() -> Result<impl tracing::Subscriber + Send + Sync> {
    let env = dotenvy::var("ENVIRONMENT")?;

    let env_filter = if env == "development" {
        "debug".to_string()
    } else {
        "info".to_string()
    };
    let env_filter = tracing_subscriber::EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new(env_filter));

    let stdout_log = tracing_subscriber::fmt::layer().pretty();
    let subscriber = tracing_subscriber::Registry::default()
        .with(env_filter)
        .with(stdout_log);

    let json_log = if env == "production" {
        let json_log = tracing_subscriber::fmt::layer().json();
        Some(json_log)
    } else {
        None
    };

    Ok(subscriber.with(json_log))
}

pub fn init_subscriber(subscriber: impl tracing::Subscriber + Send + Sync) -> Result<()> {
    tracing::subscriber::set_global_default(subscriber)?;
    Ok(())
}
