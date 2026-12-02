//! LinkedIn Marketing API client for Laravel for Rust: ad accounts, campaigns (list, create,
//! status), campaign analytics, creatives and audience counts.

use std::fmt;
use std::time::Duration;

use laravel::config::{Config, Env};
use laravel::container::Registrar;
use laravel::foundation::ServiceProvider;
use laravel::http::client::{self, PendingRequest};
use laravel::time::civil::Date;
use serde_json::{Value, json};

/// Package config, read from `LINKEDIN_ADS_*` env vars.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LinkedinAdsConfig {
    /// `LINKEDIN_ADS_ACCESS_TOKEN`. Empty sends no `Authorization` header.
    pub access_token: String,
    /// `LINKEDIN_ADS_API_VERSION`, default `v2`.
    pub version: String,
    /// `LINKEDIN_ADS_TIMEOUT` in seconds, default 8.
    pub timeout: Duration,
}

impl Default for LinkedinAdsConfig {
    fn default() -> Self {
        Self {
            access_token: String::new(),
            version: "v2".into(),
            timeout: Duration::from_secs(8),
        }
    }
}

/// A failed call.
#[derive(Debug)]
pub enum LinkedinAdsError {
    /// LinkedIn answered with an error status (`message` from the body when present).
    Api {
        status: u16,
        message: String,
    },
    Http(client::Error),
}

impl fmt::Display for LinkedinAdsError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Api { status, message } => write!(f, "LinkedIn API error ({status}): {message}"),
            Self::Http(error) => write!(f, "LinkedIn request failed: {error}"),
        }
    }
}

impl std::error::Error for LinkedinAdsError {}

pub type Result<T> = std::result::Result<T, LinkedinAdsError>;

/// Campaign settings for [`LinkedinAds::create_campaign`]. Amounts are in USD.
#[derive(Debug, Clone, PartialEq)]
pub struct NewCampaign<'a> {
    pub name: &'a str,
    /// Default `SPONSORED_UPDATES`.
    pub kind: &'a str,
    /// Default `CPC`.
    pub cost_type: &'a str,
    /// Default 5.00.
    pub unit_cost: f64,
    /// Default 100.00.
    pub daily_budget: f64,
}

impl<'a> NewCampaign<'a> {
    #[must_use]
    pub fn new(name: &'a str) -> Self {
        Self {
            name,
            kind: "SPONSORED_UPDATES",
            cost_type: "CPC",
            unit_cost: 5.0,
            daily_budget: 100.0,
        }
    }
}

/// LinkedIn Marketing API client.
#[derive(Debug, Clone, Default)]
pub struct LinkedinAds {
    config: LinkedinAdsConfig,
}

#[allow(clippy::missing_errors_doc)]
impl LinkedinAds {
    #[must_use]
    pub fn new(config: LinkedinAdsConfig) -> Self {
        Self { config }
    }

    fn http(&self) -> PendingRequest {
        let request = PendingRequest::new()
            .base_url(format!("https://api.linkedin.com/{}", self.config.version))
            .timeout(self.config.timeout)
            .accept_json()
            .header("X-RestLi-Protocol-Version", "2.0.0");
        if self.config.access_token.is_empty() {
            request
        } else {
            request.token(&self.config.access_token)
        }
    }

    async fn send(request: PendingRequest) -> Result<Value> {
        let response = request.send().await.map_err(LinkedinAdsError::Http)?;
        let body: Value = response.json().unwrap_or(Value::Null);
        if response.failed() {
            return Err(LinkedinAdsError::Api {
                status: response.status().as_u16(),
                message: body["message"]
                    .as_str()
                    .map_or_else(|| response.text().into_owned(), str::to_owned),
            });
        }
        Ok(body)
    }

    pub async fn get(&self, path: &str, query: &[(&str, String)]) -> Result<Value> {
        Self::send(self.http().get(path).query(query.to_vec())).await
    }

    pub async fn post(&self, path: &str, body: Value) -> Result<Value> {
        Self::send(self.http().post(path).json(body)).await
    }

    pub async fn accounts(&self) -> Result<Value> {
        self.get("/adAccountsV2", &[("q", "search".into())]).await
    }

    pub async fn campaigns(&self, account_id: &str) -> Result<Value> {
        self.get(
            "/adCampaignsV2",
            &[
                ("q", "search".into()),
                (
                    "search.account.values[0]",
                    format!("urn:li:sponsoredAccount:{account_id}"),
                ),
            ],
        )
        .await
    }

    /// Create a campaign in a campaign group. It starts `PAUSED`.
    pub async fn create_campaign(
        &self,
        account_id: &str,
        campaign_group_id: &str,
        campaign: &NewCampaign<'_>,
    ) -> Result<Value> {
        self.post(
            "/adCampaignsV2",
            json!({
                "account": format!("urn:li:sponsoredAccount:{account_id}"),
                "campaignGroup": format!("urn:li:sponsoredCampaignGroup:{campaign_group_id}"),
                "name": campaign.name,
                "type": campaign.kind,
                "costType": campaign.cost_type,
                "unitCost": { "amount": campaign.unit_cost, "currencyCode": "USD" },
                "dailyBudget": { "amount": campaign.daily_budget, "currencyCode": "USD" },
                "status": "PAUSED",
            }),
        )
        .await
    }

    /// `status` such as `ACTIVE`, `PAUSED`, `ARCHIVED`.
    pub async fn update_campaign_status(&self, campaign_id: &str, status: &str) -> Result<Value> {
        self.post(
            &format!("/adCampaignsV2/{campaign_id}"),
            json!({ "patch": { "$set": { "status": status } } }),
        )
        .await
    }

    /// Impressions, clicks, cost and conversions between two dates (inclusive).
    pub async fn campaign_analytics(
        &self,
        campaign_id: &str,
        start: Date,
        end: Date,
    ) -> Result<Value> {
        self.get(
            "/adAnalyticsV2",
            &[
                ("q", "analytics".into()),
                ("pivot", "CAMPAIGN".into()),
                ("dateRange.start.year", start.year().to_string()),
                ("dateRange.start.month", start.month().to_string()),
                ("dateRange.start.day", start.day().to_string()),
                ("dateRange.end.year", end.year().to_string()),
                ("dateRange.end.month", end.month().to_string()),
                ("dateRange.end.day", end.day().to_string()),
                (
                    "campaigns",
                    format!("urn:li:sponsoredCampaign:{campaign_id}"),
                ),
                (
                    "fields",
                    "impressions,clicks,costInLocalCurrency,conversions".into(),
                ),
            ],
        )
        .await
    }

    pub async fn creatives(&self, campaign_id: &str) -> Result<Value> {
        self.get(
            "/adCreativesV2",
            &[
                ("q", "search".into()),
                (
                    "search.campaign.values[0]",
                    format!("urn:li:sponsoredCampaign:{campaign_id}"),
                ),
            ],
        )
        .await
    }

    /// Audience size for targeting criteria.
    pub async fn audience_count(&self, targeting: Value) -> Result<Value> {
        self.post(
            "/audienceCountsV2",
            json!({ "audienceCriteria": targeting }),
        )
        .await
    }
}

/// Reads `LINKEDIN_ADS_*` env vars and registers a shared [`LinkedinAds`].
pub struct LinkedinAdsServiceProvider;

impl ServiceProvider for LinkedinAdsServiceProvider {
    fn config(&self, config: &mut Config, env: &Env) {
        let defaults = LinkedinAdsConfig::default();
        config.set(LinkedinAdsConfig {
            access_token: env.get("LINKEDIN_ADS_ACCESS_TOKEN").unwrap_or_default(),
            version: env
                .get::<String>("LINKEDIN_ADS_API_VERSION")
                .filter(|v| !v.is_empty())
                .unwrap_or(defaults.version),
            timeout: env
                .get::<u64>("LINKEDIN_ADS_TIMEOUT")
                .map_or(defaults.timeout, Duration::from_secs),
        });
    }

    fn register(&self, app: &mut Registrar) {
        let config = app.config().section::<LinkedinAdsConfig>().clone();
        app.instance(LinkedinAds::new(config));
    }
}
