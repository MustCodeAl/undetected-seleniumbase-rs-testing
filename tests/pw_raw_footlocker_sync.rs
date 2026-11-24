//! Converted from Python by `sbrs import-python`. Run it with `cargo test --test raw_footlocker_sync`
//! when this file is in your crate's `tests/` folder; `SB_HEADLESS=true` runs it
//! without a window.

use seleniumbase_rs::sb_cdp::State;
use seleniumbase_rs::testing::{SbCdp, rstest, sb_cdp};
use seleniumbase_rs::{Result, tokio};

#[rstest]
#[tokio::test]
async fn raw_footlocker_sync(sb_cdp: SbCdp) -> Result<()> {
    sb_cdp
        .run(async |page| {
            let attempt: Result<()> = async {
                page.goto("https://www.footlocker.com/").await?;
                let input_field = "input[name=\"query\"]";
                page.locator(input_field).wait_for(State::Visible).await?;
                tokio::time::sleep(std::time::Duration::from_secs_f64(1.5)).await;
                page.locator("button[id*=\"Agree\"]")
                    .click_if_visible()
                    .await?;
                tokio::time::sleep(std::time::Duration::from_secs_f64(1.2)).await;
                page.locator(input_field).click().await?;
                tokio::time::sleep(std::time::Duration::from_secs_f64(0.5)).await;
                let search = "Nike Shoes";
                page.locator(input_field).send_keys(search).await?;
                tokio::time::sleep(std::time::Duration::from_secs_f64(1.2)).await;
                page.locator("ul[id*=\"typeahead\"] li div").click().await?;
                tokio::time::sleep(std::time::Duration::from_secs_f64(3.5)).await;
                let elements = page.locator("a.ProductCard-link").all_waiting().await?;
                if !elements.is_empty() {
                    println!("{}", format!("**** Found results for \"{}\": ****", search));
                }
                for element in &elements {
                    println!("------------------ >>>");
                    let text = element.text().await?;
                    println!("{}", format!("* {}", text));
                }
                tokio::time::sleep(std::time::Duration::from_secs_f64(2.0)).await;
                Ok(())
            }
            .await;
            if let Err(e) = &attempt {
                println!("{}", e);
            }
            Ok(())
        })
        .await
}
