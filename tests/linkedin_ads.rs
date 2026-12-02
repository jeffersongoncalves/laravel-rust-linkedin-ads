use laravel::Application;
use laravel::config::Env;
use laravel::http::client;
use laravel::time::civil::date;
use laravel_rust_linkedin_ads::{LinkedinAds, LinkedinAdsConfig, LinkedinAdsError, NewCampaign};
use serde_json::{Value, json};

fn linkedin() -> LinkedinAds {
    LinkedinAds::new(LinkedinAdsConfig {
        access_token: "tok".into(),
        ..LinkedinAdsConfig::default()
    })
}

#[tokio::test]
async fn calls_the_marketing_api() {
    Application::configure()
        .replace_env(Env::default())
        .create()
        .scope(async || {
            let http = client::fake().with("*", json!({ "elements": [] }));
            let ads = linkedin();
            ads.campaigns("42").await.unwrap();
            ads.create_campaign("42", "7", &NewCampaign::new("Launch"))
                .await
                .unwrap();
            ads.campaign_analytics("9", date(2026, 1, 1), date(2026, 1, 31))
                .await
                .unwrap();
            ads.update_campaign_status("9", "ACTIVE").await.unwrap();

            let sent = http.sent();
            assert!(
                sent[0]
                    .url()
                    .starts_with("https://api.linkedin.com/v2/adCampaignsV2?q=search&"),
                "{}",
                sent[0].url()
            );
            assert!(sent[0].url().contains("urn%3Ali%3AsponsoredAccount%3A42"));
            assert_eq!(sent[0].header("authorization"), Some("Bearer tok"));
            assert_eq!(sent[0].header("x-restli-protocol-version"), Some("2.0.0"));

            let body: Value = sent[1].json().unwrap();
            assert_eq!(body["campaignGroup"], "urn:li:sponsoredCampaignGroup:7");
            assert_eq!(body["unitCost"]["amount"], 5.0);
            assert_eq!(body["status"], "PAUSED");

            assert!(sent[2].url().contains("dateRange.end.day=31"));
            let body: Value = sent[3].json().unwrap();
            assert_eq!(body["patch"]["$set"]["status"], "ACTIVE");
            assert!(sent[3].url().ends_with("/adCampaignsV2/9"));
        })
        .await;
}

#[tokio::test]
async fn errors() {
    Application::configure()
        .replace_env(Env::default())
        .create()
        .scope(async || {
            let http = client::fake().with(
                "*",
                client::response()
                    .status(401)
                    .json(json!({ "message": "Invalid access token", "status": 401 })),
            );
            let Err(LinkedinAdsError::Api { status, message }) =
                LinkedinAds::default().accounts().await
            else {
                panic!("expected an API error");
            };
            assert_eq!((status, message.as_str()), (401, "Invalid access token"));
            assert_eq!(http.sent()[0].header("authorization"), None);
        })
        .await;
}
