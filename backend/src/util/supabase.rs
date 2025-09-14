use color_eyre::{Result, eyre::eyre};
use supabase_rs::{SupabaseClient, storage::SupabaseStorage};

pub fn create_client() -> Result<SupabaseClient> {
    SupabaseClient::new(dotenvy::var("SUPABASE_URL")?, dotenvy::var("SUPABASE_KEY")?)
        .map_err(|err| eyre!(err))
}

pub fn create_storage_client(bucket_name: &str, filename: &str) -> Result<SupabaseStorage> {
    Ok(SupabaseStorage {
        supabase_url: dotenvy::var("SUPABASE_URL")?,
        bucket_name: bucket_name.to_string(),
        filename: filename.to_string(),
    })
}
