//! Unique test for seleniumbase-rs: Concurrent isolated browser contexts in a shared pool.

use seleniumbase_rs::sb_cdp::{BrowserPool, ContextOptions, LaunchOptions, PoolOptions};
use seleniumbase_rs::{Result, tokio};
use std::sync::Arc;

#[tokio::test]
async fn test_multi_persona_pool() -> Result<()> {
    let launch_opts = LaunchOptions::builder().headless(true).build()?;
    let pool_opts = PoolOptions::builder().max_browsers(2).build()?;
    let pool = Arc::new(BrowserPool::new(launch_opts, pool_opts));

    let ctx1 = ContextOptions::new();
    let ctx2 = ContextOptions::new();

    let pool_clone = Arc::clone(&pool);
    let t1 = tokio::spawn(async move {
        let lease = pool_clone.acquire_with(ctx1).await?;
        let page = lease.page();
        page.goto("https://bot.sannysoft.com").await?;
        lease.release().await;
        Ok::<(), seleniumbase_rs::SeleniumBaseError>(())
    });

    let pool_clone2 = Arc::clone(&pool);
    let t2 = tokio::spawn(async move {
        let lease = pool_clone2.acquire_with(ctx2).await?;
        let page = lease.page();
        page.goto("https://nowsecure.nl").await?;
        lease.release().await;
        Ok::<(), seleniumbase_rs::SeleniumBaseError>(())
    });

    t1.await.expect("persona task 1 panicked")?;
    t2.await.expect("persona task 2 panicked")?;

    pool.close().await;
    Ok(())
}
