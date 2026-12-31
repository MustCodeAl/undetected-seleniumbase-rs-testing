//! Pure CDP prompt submission flow in CI environments with optional proxy configuration.

use seleniumbase_rs::sb_cdp::State;
use seleniumbase_rs::testing::{SbCdp, rstest, sb_cdp};
use seleniumbase_rs::{Result, SeleniumBaseError, tokio};

fn has_configured_proxy() -> bool {
    std::env::var("SB_PROXY")
        .or_else(|_| std::env::var("PROXY_SERVER"))
        .is_ok_and(|val| !val.trim().is_empty())
}

#[rstest]
#[tokio::test]
async fn raw_chatgpt_gha(sb_cdp: SbCdp) -> Result<()> {
    let proxy_configured = has_configured_proxy();
    tracing::info!(proxy_configured, "starting Pure CDP prompt flow");
    sb_cdp
        .run(async |page| {
            page.goto("https://chatgpt.com/").await?;
            let close_1 = "button[aria-label=\"Close dialog\"]";
            let close_2 = "button[data-testid=\"close-button\"]";
            page.locator(close_1).click_if_visible().await?;
            page.locator(close_2).click_if_visible().await?;
            let query = "Compare Playwright to SeleniumBase in under 178 words";
            page.locator("#prompt-textarea, #mobile-composer-prompt")
                .send_keys(query)
                .await?;
            page.locator("button[data-testid=\"send-button\"], button[aria-label*=\"Send\"]")
                .click()
                .await?;
            tracing::info!(query = %query, "submitted prompt");
            let chat = page.locator(
                "[data-message-author-role=\"assistant\"] .markdown, [data-assistant-markdown]",
            );
            chat.wait_for(State::Visible).await?;
            let _ = page
                .locator("button[data-testid=\"stop-button\"]")
                .wait_for(State::Hidden)
                .await;
            let soup = chat.text().await?.trim().replace("\n\n\n", "\n\n");
            tracing::info!(response = %soup, "received assistant response");
            if soup.is_empty() {
                return Err(SeleniumBaseError::assertion_failed(
                    "assistant response must not be empty",
                ));
            }
            page.screenshot().await?;
            Ok(())
        })
        .await
}
