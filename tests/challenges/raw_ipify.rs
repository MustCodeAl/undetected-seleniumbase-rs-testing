//! Public IP verification against `api.ipify.org` using `run_cdp_test`.

use seleniumbase_rs::run_cdp_test;
use seleniumbase_rs::sb_cdp::LaunchOptions;
use seleniumbase_rs::{Result, SeleniumBaseError, tokio};
use std::net::IpAddr;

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
async fn raw_ipify() -> Result<()> {
    let options = launch_options_from_env()?;
    run_cdp_test(options, async |page| {
        page.goto("https://api.ipify.org/").await?;
        let source = page.content().await?;
        let body = page.locator("body").text().await?;
        let ip = body.trim();
        tracing::info!(ip = %ip, "public IP returned by ipify");
        if source.is_empty() {
            return Err(SeleniumBaseError::assertion_failed(
                "page source from ipify must not be empty",
            ));
        }
        if ip.parse::<IpAddr>().is_err() {
            return Err(SeleniumBaseError::assertion_failed(format!(
                "expected valid IPv4 or IPv6 address from ipify, got: {ip}"
            )));
        }
        Ok(())
    })
    .await
}
