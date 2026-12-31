//! Converted from Python by `sbrs import-python`. Run it with `cargo test --test raw_chatgpt`
//! when this file is in your crate's `tests/` folder; `SB_HEADLESS=true` runs it
//! without a window.

use seleniumbase_rs::sb_cdp::State;
use seleniumbase_rs::testing::{SbCdp, rstest, sb_cdp};
use seleniumbase_rs::{Result, SeleniumBaseError, tokio};

#[rstest]
#[tokio::test]
async fn raw_chatgpt(sb_cdp: SbCdp) -> Result<()> {
    sb_cdp
        .run(async |page| {
            page.goto("https://chatgpt.com/").await?;
            tokio::time::sleep(tokio::time::Duration::from_secs_f64(3.0)).await;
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
            println!("*** Input for ChatGPT: ***\n\"{query}\"");
            tokio::time::sleep(tokio::time::Duration::from_secs_f64(3.0)).await;
            let _ = page
                .locator("button[data-testid=\"stop-button\"]")
                .wait_for(State::Hidden)
                .await;
            let chat = page.locator(
                "[data-message-author-role=\"assistant\"] .markdown, [data-assistant-markdown]",
            );
            let soup = chat.text().await?.trim().replace("\n\n\n", "\n\n");
            if soup.is_empty() {
                return Err(SeleniumBaseError::assertion_failed(
                    "expected non-empty ChatGPT assistant response",
                ));
            }
            println!("*** Response from ChatGPT: ***\n{soup}");
            tokio::time::sleep(tokio::time::Duration::from_secs_f64(3.0)).await;
            page.screenshot().await?;
            Ok(())
        })
        .await
}
