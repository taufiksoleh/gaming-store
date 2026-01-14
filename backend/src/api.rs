use reqwest::Client;
use shared::{Game, Product};

pub struct GamingApiClient {
    client: Client,
    base_url: String,
}

impl GamingApiClient {
    pub fn new(base_url: String) -> Self {
        Self {
            client: Client::new(),
            base_url,
        }
    }

    pub async fn fetch_games(&self) -> Result<Vec<Game>, Box<dyn std::error::Error>> {
        let url = format!("{}/games", self.base_url);
        let response = self.client.get(&url).send().await?;
        let games = response.json::<Vec<Game>>().await?;
        Ok(games)
    }

    pub async fn fetch_products(&self, game_id: &str) -> Result<Vec<Product>, Box<dyn std::error::Error>> {
        let url = format!("{}/products/{}", self.base_url, game_id);
        let response = self.client.get(&url).send().await?;
        let products = response.json::<Vec<Product>>().await?;
        Ok(products)
    }
}
