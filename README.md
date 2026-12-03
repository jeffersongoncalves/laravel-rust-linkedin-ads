![Laravel Rust LinkedIn Ads](banners/laravel-rust-linkedin-ads.png)

# Laravel Rust LinkedIn Ads

[![Release](https://img.shields.io/github/v/release/jeffersongoncalves/laravel-rust-linkedin-ads?style=flat-square)](https://github.com/jeffersongoncalves/laravel-rust-linkedin-ads/releases)
[![Tests](https://img.shields.io/github/actions/workflow/status/jeffersongoncalves/laravel-rust-linkedin-ads/tests.yml?branch=main&label=tests&style=flat-square)](https://github.com/jeffersongoncalves/laravel-rust-linkedin-ads/actions/workflows/tests.yml)
[![License](https://img.shields.io/github/license/jeffersongoncalves/laravel-rust-linkedin-ads?style=flat-square)](LICENSE.md)

LinkedIn Marketing API client for [Laravel for Rust](https://laravel.com/rust). It covers:

- ad accounts;
- campaigns: list, create and change status;
- campaign analytics for a date range;
- creatives;
- audience counts.

Built on the framework's HTTP client — `laravel::http::client::fake()` works in your tests.

Rust port of [jeffersongoncalves/laravel-linkedin-ads](https://github.com/jeffersongoncalves/laravel-linkedin-ads).

> Laravel for Rust is in beta (0.x). This crate follows it and may break with it until 1.0.

## Installation

```toml
[dependencies]
laravel-rust-linkedin-ads = { git = "https://github.com/jeffersongoncalves/laravel-rust-linkedin-ads" }
```

```rust
Application::configure()
    .with_providers(|providers| {
        providers.add(laravel_rust_linkedin_ads::LinkedinAdsServiceProvider);
    })
```

## Configuration

| Env | Default | Meaning |
|---|---|---|
| `LINKEDIN_ADS_ACCESS_TOKEN` | — | OAuth access token; empty sends no `Authorization` header |
| `LINKEDIN_ADS_API_VERSION` | `v2` | API version in the URL |
| `LINKEDIN_ADS_TIMEOUT` | `8` | Request timeout in seconds |

## Usage

```rust
use laravel::container::Inject;
use laravel::time::civil::date;
use laravel_rust_linkedin_ads::{LinkedinAds, LinkedinAdsError, NewCampaign};

async fn example(linkedin: Inject<LinkedinAds>) -> Result<(), LinkedinAdsError> {
    linkedin.accounts().await?;
    linkedin.campaigns("508000000").await?;

    // PAUSED, CPC 5.00 USD, 100.00 USD a day unless you change the fields.
    let campaign = NewCampaign { daily_budget: 50.0, ..NewCampaign::new("Launch") };
    linkedin.create_campaign("508000000", "612000000", &campaign).await?;
    linkedin.update_campaign_status("140000000", "ACTIVE").await?;

    linkedin.campaign_analytics("140000000", date(2026, 11, 1), date(2026, 11, 30)).await?;
    linkedin.creatives("140000000").await?;
    linkedin.audience_count(serde_json::json!({ "include": { "and": [] } })).await?;
    Ok(())
}
```

Ids are plain numbers; the client builds the `urn:li:...` values. Every call returns LinkedIn's JSON as `serde_json::Value`. Requests send `X-RestLi-Protocol-Version: 2.0.0`.

Errors:

- `Api { status, message }`: LinkedIn refused the call (`message` comes from the body).
- `Http`: the request itself failed.

The PHP package returned `null` and logged a warning on failure; this crate returns the error instead.

## Testing

```bash
cargo test
```

## License

The MIT License (MIT). See [LICENSE](LICENSE.md).
