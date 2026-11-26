//! Concurrent isolated browser contexts with distinct stealth personas in a shared pool.

use seleniumbase_rs::sb_cdp::{BrowserPool, ContextOptions, LaunchOptions, PoolOptions};
use seleniumbase_rs::{Result, tokio};

fn launch_options_from_env() -> Result<LaunchOptions> {
    let headless = std::env::var("SB_HEADLESS").is_ok_and(|val| {
        matches!(
            val.trim().to_ascii_lowercase().as_str(),
            "1" | "true" | "yes" | "on"
        )
    });
    let mut builder = LaunchOptions::builder();
    if headless {
        builder = builder.headless(true);
    }
    builder.build()
}

#[tokio::test]
async fn multi_uc() -> Result<()> {
    let launch_opts = launch_options_from_env()?;
    let pool_opts = PoolOptions::builder().max_browsers(2).build()?;
    let pool = BrowserPool::new(launch_opts, pool_opts);

    let ctx_win = ContextOptions::new();
    let ctx_mac = ContextOptions::new();

    let flow_one = async {
        let lease = pool.acquire_with(ctx_win).await?;
        let outcome = async {
            let page = lease.page();
            page.goto("https://seleniumbase.io/demo_page").await?;
            page.locator("h1")
                .expect()
                .to_contain_text("Demo Page")
                .await
        }
        .await;
        lease.release().await;
        outcome
    };

    let flow_two = async {
        let lease = pool.acquire_with(ctx_mac).await?;
        let outcome = async {
            let page = lease.page();
            page.goto("https://seleniumbase.io/hobbit/login").await?;
            page.locator("button:not([disabled])").click().await?;
            page.locator("html")
                .expect()
                .to_contain_text("Welcome to Middle Earth!")
                .await
        }
        .await;
        lease.release().await;
        outcome
    };

    let (res_one, res_two) = tokio::join!(flow_one, flow_two);
    pool.close().await;

    res_one?;
    res_two
}
