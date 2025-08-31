use s3::{Bucket, BucketConfiguration, creds::Credentials};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    unsafe {
        std::env::set_var("RUST_LOG", "debug");
    }
    tracing_subscriber::fmt()
        .with_env_filter(tracing_subscriber::EnvFilter::from_default_env())
        .init();
    let credentials = Credentials::new(
        Some("WOfousoGp9LxkENelPMW"),
        Some("4vIbSVDfwjeggeHNb4TxCOLmNGXT1Rw5wleFANRt"),
        None,
        None,
        None,
    )?;
    let region = s3::Region::Custom {
        region: "test".to_string(),
        endpoint: "http://127.0.0.1:9000".to_string(),
    };

    let mut bucket = Bucket::new("tux-io-test", region.clone(), credentials.clone())?;
    bucket.set_path_style();
    println!("Checking if bucket exists...");
    if !bucket.exists().await? {
        Bucket::create_with_path_style(
            "tux-io-test",
            region,
            credentials,
            BucketConfiguration::default(),
        )
        .await?;
        println!("Bucket created successfully.");
    } else {
        println!("Bucket already exists.");
    }
    if let Err(e) = bucket.put_object("/test", b"Hello, S3!").await {
        eprintln!("Failed to put object: {}", e);
    } else {
        println!("Object uploaded successfully.");
    }

    bucket.put_object("/test/test2", b"Hello, S3!").await?;

    Ok(())
}
