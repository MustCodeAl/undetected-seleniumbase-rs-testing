//! Converted from Python by `sbrs import-python`. Run it with `cargo test --test raw_homedepot`
//! when this file is in your crate's `tests/` folder; `SB_HEADLESS=true` runs it
//! without a window. A comment marks each statement it could not convert.

use seleniumbase_rs::sb_cdp::{State};
use seleniumbase_rs::testing::{rstest, sb_cdp, SbCdp};
use seleniumbase_rs::{tokio, Result};

#[rstest]
#[tokio::test]
async fn raw_homedepot(sb_cdp: SbCdp) -> Result<()> {
    sb_cdp
        .run(async |page| {
            // SB(uc=True, test=True, guest=True): the browser settings come from the SB_* variables and the settings file
            page.goto("https://www.homedepot.com/").await?;
            tokio::time::sleep(std::time::Duration::from_secs_f64(1.5)).await;
            // TODO(source line 7): SeleniumBase CDP method 'click_if_visible' needs manual migration
            //     sb.click_if_visible('[data-testid="CloseIcon"]', timeout=3)
            tokio::time::sleep(std::time::Duration::from_secs_f64(1.2)).await;
            let search_box = "input#typeahead-search-field-input";
            let search = "Computer Chair";
            let category = "Gaming Chairs";
            let required_text = "Chair";
            page.locator(search_box).click().await?;
            tokio::time::sleep(std::time::Duration::from_secs_f64(0.8)).await;
            page.locator(search_box).send_keys(search).await?;
            tokio::time::sleep(std::time::Duration::from_secs_f64(0.6)).await;
            page.locator("button#typeahead-search-icon-button").click().await?;
            tokio::time::sleep(std::time::Duration::from_secs_f64(3.8)).await;
            page.locator(&format!("a[aria-label=\"{}\"]", category)).click().await?;
            tokio::time::sleep(std::time::Duration::from_secs_f64(3.8)).await;
            println!("{}", format!("*** Home Depot Search for \"{}\":", search));
            println!("{}", format!("    (Results must contain \"{}\".)", required_text));
            let mut unique_item_text: Vec<String> = Vec::new();
            let product_pod = "div[data-testid=\"product-pod\"]";
            page.locator(product_pod).wait_for(State::Visible).await?;
            // TODO(source line 26): SeleniumBase CDP method 'get_beautiful_soup' needs manual migration
            //     soup = sb.get_beautiful_soup()
            // TODO(source line 27): `soup.select()` is not translated
            //     items = soup.select(product_pod)
            // TODO(source line 28): 'items' is not defined because its assignment was not converted
            //     for item in items:
            Ok(())
        })
        .await
}
