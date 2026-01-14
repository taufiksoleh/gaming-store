use gloo_net::http::Request;
use shared::*;

const API_BASE_URL: &str = "http://localhost:3000/api";

pub async fn fetch_games(category: Option<String>) -> Result<Vec<Game>, gloo_net::Error> {
    let url = if let Some(cat) = category {
        format!("{}/games?category={}", API_BASE_URL, cat)
    } else {
        format!("{}/games", API_BASE_URL)
    };

    let response = Request::get(&url).send().await?;
    let api_response: ApiResponse<Vec<Game>> = response.json().await?;

    Ok(api_response.data.unwrap_or_default())
}

pub async fn fetch_game_by_id(id: &str) -> Result<Game, gloo_net::Error> {
    let url = format!("{}/games/{}", API_BASE_URL, id);
    let response = Request::get(&url).send().await?;
    let api_response: ApiResponse<Game> = response.json().await?;

    api_response.data.ok_or_else(|| {
        gloo_net::Error::JsError("Game not found".into())
    })
}

pub async fn fetch_categories() -> Result<Vec<Category>, gloo_net::Error> {
    let url = format!("{}/categories", API_BASE_URL);
    let response = Request::get(&url).send().await?;
    let api_response: ApiResponse<Vec<Category>> = response.json().await?;

    Ok(api_response.data.unwrap_or_default())
}

pub async fn fetch_products(game_id: Option<String>) -> Result<Vec<Product>, gloo_net::Error> {
    let url = if let Some(gid) = game_id {
        format!("{}/products?game_id={}", API_BASE_URL, gid)
    } else {
        format!("{}/products", API_BASE_URL)
    };

    let response = Request::get(&url).send().await?;
    let api_response: ApiResponse<Vec<Product>> = response.json().await?;

    Ok(api_response.data.unwrap_or_default())
}

pub async fn fetch_product_by_id(id: &str) -> Result<Product, gloo_net::Error> {
    let url = format!("{}/products/{}", API_BASE_URL, id);
    let response = Request::get(&url).send().await?;
    let api_response: ApiResponse<Product> = response.json().await?;

    api_response.data.ok_or_else(|| {
        gloo_net::Error::JsError("Product not found".into())
    })
}

pub async fn create_order(request: CreateOrderRequest) -> Result<Order, gloo_net::Error> {
    let url = format!("{}/orders", API_BASE_URL);
    let response = Request::post(&url)
        .json(&request)?
        .send()
        .await?;

    let api_response: ApiResponse<Order> = response.json().await?;

    api_response.data.ok_or_else(|| {
        gloo_net::Error::JsError("Failed to create order".into())
    })
}

pub async fn fetch_order(id: &str) -> Result<Order, gloo_net::Error> {
    let url = format!("{}/orders/{}", API_BASE_URL, id);
    let response = Request::get(&url).send().await?;
    let api_response: ApiResponse<Order> = response.json().await?;

    api_response.data.ok_or_else(|| {
        gloo_net::Error::JsError("Order not found".into())
    })
}
