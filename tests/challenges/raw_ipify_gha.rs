//! CI IP inspection across WebDriver and Pure CDP engines with optional proxy configuration.

use seleniumbase_rs::testing::{Sb, SbCdp, rstest, sb, sb_cdp};
use seleniumbase_rs::{Result, SeleniumBaseError, tokio};
use std::net::IpAddr;

fn configured_proxy() -> Option<String> {
    std::env::var("SB_PROXY")
        .or_else(|_| std::env::var("PROXY_SERVER"))
        .ok()
        .map(|val| val.trim().to_owned())
        .filter(|val| !val.is_empty())
}

#[rstest]
#[tokio::test]
async fn raw_ipify_gha_1(sb: Sb) -> Result<()> {
    sb.run(async |sb| {
        sb.open("https://api.ipify.org/").await?;
        let source = sb.page_source().await?;
        let body = sb.text("body").await?;
        let ip = body.trim();
        tracing::info!(ip = %ip, "direct WebDriver IP from ipify");
        if source.is_empty() {
            return Err(SeleniumBaseError::assertion_failed(
                "page source must not be empty",
            ));
        }
        if ip.parse::<IpAddr>().is_err() {
            return Err(SeleniumBaseError::assertion_failed(format!(
                "expected valid IP address from ipify, got: {ip}"
            )));
        }
        Ok(())
    })
    .await
}

#[rstest]
#[tokio::test]
async fn raw_ipify_gha_2(sb: Sb) -> Result<()> {
    let proxy_present = configured_proxy().is_some();
    tracing::info!(
        proxy_configured = proxy_present,
        "running WebDriver ipify check"
    );
    sb.run(async |sb| {
        sb.open("https://api.ipify.org/").await?;
        let source = sb.page_source().await?;
        let body = sb.text("body").await?;
        let ip = body.trim();
        tracing::info!(ip = %ip, proxy_configured = proxy_present, "WebDriver IP from ipify");
        if source.is_empty() {
            return Err(SeleniumBaseError::assertion_failed(
                "page source must not be empty",
            ));
        }
        if ip.parse::<IpAddr>().is_err() {
            return Err(SeleniumBaseError::assertion_failed(format!(
                "expected valid IP address from ipify, got: {ip}"
            )));
        }
        Ok(())
    })
    .await
}

#[rstest]
#[tokio::test]
async fn raw_ipify_gha_3(sb_cdp: SbCdp) -> Result<()> {
    let proxy_present = configured_proxy().is_some();
    tracing::info!(
        proxy_configured = proxy_present,
        "running Pure CDP ipify check"
    );
    sb_cdp
        .run(async |page| {
            page.goto("https://api.ipify.org/").await?;
            let content = page.content().await?;
            let body = page.locator("body").text().await?;
            let ip = body.trim();
            tracing::info!(ip = %ip, proxy_configured = proxy_present, "Pure CDP IP from ipify");
            if content.is_empty() {
                return Err(SeleniumBaseError::assertion_failed(
                    "page content must not be empty",
                ));
            }
            if ip.parse::<IpAddr>().is_err() {
                return Err(SeleniumBaseError::assertion_failed(format!(
                    "expected valid IP address from ipify, got: {ip}"
                )));
            }
            Ok(())
        })
        .await
}
