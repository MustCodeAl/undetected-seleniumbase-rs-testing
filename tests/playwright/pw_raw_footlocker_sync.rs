//! Converted from Python by `sbrs import-python`. Run it with `cargo test --test pw_raw_footlocker_sync`
//! when this file is in your crate's `tests/` folder; `SB_HEADLESS=true` runs it
//! without a window.

use seleniumbase_rs::sb_cdp::State;
use seleniumbase_rs::testing::{SbCdp, rstest, sb_cdp};
use seleniumbase_rs::{Result, SeleniumBaseError, tokio};

#[rstest]
#[tokio::test]
async fn raw_footlocker_sync(sb_cdp: SbCdp) -> Result<()> {
    sb_cdp
        .run(async |page| {
            let attempt: Result<()> = async {
                page.goto("https://www.footlocker.com/").await?;
                let input_field = "input[name=\"query\"]";
                page.locator(input_field).wait_for(State::Visible).await?;
                tokio::time::sleep(tokio::time::Duration::from_secs_f64(1.5)).await;
                page.locator("button[id*=\"Agree\"]")
                    .click_if_visible()
                    .await?;
                tokio::time::sleep(tokio::time::Duration::from_secs_f64(1.2)).await;
                page.locator(input_field).click().await?;
                tokio::time::sleep(tokio::time::Duration::from_secs_f64(0.5)).await;
                let search = "Nike Shoes";
                page.locator(input_field).send_keys(search).await?;
                tokio::time::sleep(tokio::time::Duration::from_secs_f64(1.2)).await;
                page.locator("ul[id*=\"typeahead\"] li div").click().await?;
                tokio::time::sleep(tokio::time::Duration::from_secs_f64(3.5)).await;
                let elements = page.locator("a.ProductCard-link").all_waiting().await?;
                if elements.is_empty() {
                    return Err(SeleniumBaseError::assertion_failed(format!(
                        "expected at least one Foot Locker product card for '{search}'"
                    )));
                }
                println!("**** Found results for \"{search}\": ****");
                for element in &elements {
                    println!("------------------ >>>");
                    let text = element.text().await?;
                    println!("* {text}");
                }
                tokio::time::sleep(tokio::time::Duration::from_secs_f64(2.0)).await;
                Ok(())
            }
            .await;
            attempt
        })
        .await
}
