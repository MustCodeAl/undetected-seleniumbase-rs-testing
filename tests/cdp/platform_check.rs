//! Host operating system and CPU architecture inspection during browser runs.

use seleniumbase_rs::testing::{Sb, rstest, sb};
use seleniumbase_rs::{Result, SeleniumBaseError, tokio};
use std::env::consts::{ARCH, FAMILY, OS};

#[rstest]
#[tokio::test]
async fn platform_check(sb: Sb) -> Result<()> {
    sb.run(async |sb| {
        tracing::info!(
            os = OS,
            arch = ARCH,
            family = FAMILY,
            "host platform constants"
        );
        if OS.is_empty() {
            return Err(SeleniumBaseError::assertion_failed(
                "OS constant must not be empty",
            ));
        }
        if ARCH.is_empty() {
            return Err(SeleniumBaseError::assertion_failed(
                "ARCH constant must not be empty",
            ));
        }
        if FAMILY.is_empty() {
            return Err(SeleniumBaseError::assertion_failed(
                "FAMILY constant must not be empty",
            ));
        }

        sb.open("data:text/html,<!doctype html><title>Platform</title><h1 id=\"host\">Ready</h1>")
            .await?;
        sb.assert_text("Ready", "#host").await
    })
    .await
}
