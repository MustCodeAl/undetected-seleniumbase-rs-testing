//! Converted from Python by `sbrs import-python`. Run it with `cargo test --test pw_raw_seatgeek_sync`
//! when this file is in your crate's `tests/` folder; `SB_HEADLESS=true` runs it
//! without a window.

use seleniumbase_rs::sb_cdp::State;
use seleniumbase_rs::testing::{SbCdp, rstest, sb_cdp};
use seleniumbase_rs::{Result, SeleniumBaseError, tokio};

#[rstest]
#[tokio::test]
async fn raw_seatgeek_sync(sb_cdp: SbCdp) -> Result<()> {
    sb_cdp
        .run(async |page| {
            page.goto("https://seatgeek.com/").await?;
            let attempt: Result<()> = async {
                let input_field = "input[name=\"search\"]";
                page.locator(input_field).wait_for(State::Visible).await?;
                tokio::time::sleep(tokio::time::Duration::from_secs_f64(1.6)).await;
                let query = "Jerry Seinfeld";
                page.locator(input_field).send_keys(query).await?;
                tokio::time::sleep(tokio::time::Duration::from_secs_f64(1.6)).await;
                page.locator("li#active-result-item").click().await?;
                tokio::time::sleep(tokio::time::Duration::from_secs_f64(4.2)).await;
                println!("*** SeatGeek Search for \"{query}\":");
                let items = page
                    .locator("[data-testid=\"listing-item\"]")
                    .all_waiting()
                    .await?;
                if items.is_empty() {
                    return Err(SeleniumBaseError::assertion_failed(format!(
                        "expected at least one SeatGeek listing for '{query}'"
                    )));
                }
                for item in &items {
                    let text = item.text().await?;
                    println!("* {text}");
                }
                Ok(())
            }
            .await;
            attempt
        })
        .await
}
