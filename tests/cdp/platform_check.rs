//! Host operating system and CPU architecture inspection during browser runs.

use seleniumbase_rs::testing::{Sb, rstest, sb};
use seleniumbase_rs::{Result, tokio};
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
        assert!(!OS.is_empty(), "OS constant must not be empty");
        assert!(!ARCH.is_empty(), "ARCH constant must not be empty");
        assert!(!FAMILY.is_empty(), "FAMILY constant must not be empty");

        sb.open("data:text/html,<!doctype html><title>Platform</title><h1 id=\"host\">Ready</h1>")
            .await?;
        sb.assert_text("Ready", "#host").await
    })
    .await
}
