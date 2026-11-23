//! Unique test for seleniumbase-rs: Concurrent isolated personas with distinct fingerprints in a shared pool.

use std::sync::Arc;
use seleniumbase_rs::evasion::Fingerprint;
use seleniumbase_rs::sb_cdp::{BrowserPool, ContextOptions, LaunchOptions, PoolOptions};
use seleniumbase_rs::{tokio, OsType, Result};

#[tokio::test]
async fn test_multi_persona_pool() -> Result<()> {
    let launch_opts = LaunchOptions::builder().headless(true).build()?;
    let pool_opts = PoolOptions::builder().max_browsers(2).build()?;
    let pool = Arc::new(BrowserPool::new(launch_opts, pool_opts));

    // Persona 1: Windows persona
    let fp1 = Fingerprint::builder().os(OsType::Windows).build();
    let ctx1 = ContextOptions::builder().with_fingerprint(fp1).build();

    // Persona 2: Mac persona
    let fp2 = Fingerprint::builder().os(OsType::Macos).build();
    let ctx2 = ContextOptions::builder().with_fingerprint(fp2).build();

    let pool_clone = Arc::clone(&pool);
    let t1 = tokio::spawn(async move {
        let lease = pool_clone.acquire_with(&ctx1).await?;
        let page = lease.page();
        page.goto("https://bot.sannysoft.com").await?;
        lease.release().await;
        Ok::<(), seleniumbase_rs::SeleniumBaseError>(())
    });

    let pool_clone2 = Arc::clone(&pool);
    let t2 = tokio::spawn(async move {
        let lease = pool_clone2.acquire_with(&ctx2).await?;
        let page = lease.page();
        page.goto("https://nowsecure.nl").await?;
        lease.release().await;
        Ok::<(), seleniumbase_rs::SeleniumBaseError>(())
    });

    t1.await.unwrap()?;
    t2.await.unwrap()?;

    pool.close().await;
    Ok(())
}
