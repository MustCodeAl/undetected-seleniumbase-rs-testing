//! Converted from Python by `sbrs import-python`. Run it with `cargo test --test raw_chatgpt_gha`
//! when this file is in your crate's `tests/` folder; `SB_HEADLESS=true` runs it
//! without a window. A comment marks each statement it could not convert.

use seleniumbase_rs::sb_cdp::{State};
use seleniumbase_rs::testing::{rstest, sb_cdp, SbCdp};
use seleniumbase_rs::{tokio, Result};

// TODO(source line 5): this statement outside a test is not converted

#[rstest]
#[tokio::test]
async fn raw_chatgpt_gha(sb_cdp: SbCdp) -> Result<()> {
    sb_cdp
        .run(async |page| {
            // SB(uc=True, test=True, proxy=proxy): the browser settings come from the SB_* variables and the settings file
            page.goto("https://chatgpt.com/").await?;
            tokio::time::sleep(std::time::Duration::from_secs_f64(3.0)).await;
            let close_1 = "button[aria-label=\"Close dialog\"]";
            let close_2 = "button[data-testid=\"close-button\"]";
            // TODO(source line 16): SeleniumBase CDP method 'click_if_visible' needs manual migration
            //     sb.click_if_visible("%s, %s" % (close_1, close_2))
            let query = "Compare Playwright to SeleniumBase in under 178 words";
            page.locator("#prompt-textarea, #mobile-composer-prompt").send_keys(query).await?;
            page.locator("button[data-testid=\"send-button\"], button[aria-label*=\"Send\"]").click().await?;
            println!("{}", format!("*** Input for ChatGPT: ***\n\"{}\"", query));
            tokio::time::sleep(std::time::Duration::from_secs_f64(3.0)).await;
            // TODO(source line 22): this `with` block is not translated: its body follows without the context manager
            //     with suppress(Exception):
            // The "Stop" button disappears when ChatGPT is done typing a response
            page.locator("button[data-testid=\"stop-button\"]").wait_for(State::Hidden).await?;
            let chat = page.locator("[data-message-author-role=\"assistant\"] .markdown, [data-assistant-markdown]");
            // TODO(source line 31): SeleniumBase CDP method 'get_beautiful_soup' needs manual migration
            //     soup = sb.get_beautiful_soup(chat.get_html()).text.strip()
            // TODO(source line 32): `soup.replace()` is not translated
            //     soup = soup.replace("\n\n\n", "\n\n")
            // TODO(source line 33): 'soup' is not defined because its assignment was not converted
            //     print("*** Response from ChatGPT: ***\n%s" % soup)
            tokio::time::sleep(std::time::Duration::from_secs_f64(3.0)).await;
            // TODO(source line 35): SeleniumBase CDP method 'save_screenshot_to_logs' needs manual migration
            //     sb.save_screenshot_to_logs()
            Ok(())
        })
        .await
}
