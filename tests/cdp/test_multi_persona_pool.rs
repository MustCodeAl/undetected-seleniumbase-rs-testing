//! Unique test for seleniumbase-rs: Concurrent isolated browser contexts in a shared pool.

use seleniumbase_rs::sb_cdp::{BrowserPool, ContextOptions, LaunchOptions, PoolOptions};
use seleniumbase_rs::{Result, SeleniumBaseError, tokio};

#[tokio::test]
async fn test_multi_persona_pool() -> Result<()> {
    let launch_opts = LaunchOptions::builder().headless(true).build()?;
    let pool_opts = PoolOptions::builder().max_browsers(2).build()?;
    let pool = BrowserPool::new(launch_opts, pool_opts);

    let ctx1 = ContextOptions::new();
    let ctx2 = ContextOptions::new();

    let t1 = async {
        let lease = pool.acquire_with(ctx1).await?;
        let page = lease.page();
        page.goto("https://bot.sannysoft.com").await?;
        page.locator("#webdriver-result")
            .expect()
            .to_contain_text("missing")
            .await?;
        lease.release().await;
        Ok::<(), SeleniumBaseError>(())
    };

    let t2 = async {
        let lease = pool.acquire_with(ctx2).await?;
        let page = lease.page();
        page.goto("https://seleniumbase.io/demo_page").await?;
        page.locator("h1")
            .expect()
            .to_contain_text("Demo Page")
            .await?;
        lease.release().await;
        Ok::<(), SeleniumBaseError>(())
    };

    let run_result = tokio::try_join!(t1, t2);
    pool.close().await;
    run_result?;
    Ok(())
}
