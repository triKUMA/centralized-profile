use backend::util::{supabase, telemetry};
use color_eyre::{Result, eyre::eyre};

#[tokio::main]
async fn main() -> Result<()> {
    color_eyre::install()?;
    dotenvy::dotenv()?;

    let subscriber = telemetry::get_subscriber()?;
    telemetry::init_subscriber(subscriber)?;

    let supabase_client = supabase::create_client()?;

    let profiles = supabase_client
        .select("profiles")
        .execute()
        .await
        .map_err(|err| eyre!(err))?;

    tracing::info!("Profiles: {:?}", profiles);

    Ok(())
}
