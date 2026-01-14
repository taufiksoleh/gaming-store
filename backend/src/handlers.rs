use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
    response::Json,
};
use serde::Deserialize;
use shared::*;
use uuid::Uuid;

use crate::{db, state::AppState};

#[derive(Deserialize)]
pub struct GameQuery {
    pub category: Option<String>,
}

#[derive(Deserialize)]
pub struct ProductQuery {
    pub game_id: Option<String>,
}

pub async fn get_games(
    State(state): State<AppState>,
    Query(query): Query<GameQuery>,
) -> Result<Json<ApiResponse<Vec<Game>>>, StatusCode> {
    match db::get_games(&state.db, query.category).await {
        Ok(games) => Ok(Json(ApiResponse {
            success: true,
            data: Some(games),
            message: None,
        })),
        Err(_) => Err(StatusCode::INTERNAL_SERVER_ERROR),
    }
}

pub async fn get_game_by_id(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<ApiResponse<Game>>, StatusCode> {
    match db::get_game_by_id(&state.db, &id).await {
        Ok(Some(game)) => Ok(Json(ApiResponse {
            success: true,
            data: Some(game),
            message: None,
        })),
        Ok(None) => Err(StatusCode::NOT_FOUND),
        Err(_) => Err(StatusCode::INTERNAL_SERVER_ERROR),
    }
}

pub async fn get_categories(
    State(_state): State<AppState>,
) -> Result<Json<ApiResponse<Vec<Category>>>, StatusCode> {
    let categories = vec![
        Category {
            id: "moba".to_string(),
            name: "MOBA".to_string(),
            slug: "moba".to_string(),
            icon: Some("🎮".to_string()),
            game_count: 5,
        },
        Category {
            id: "battle-royale".to_string(),
            name: "Battle Royale".to_string(),
            slug: "battle-royale".to_string(),
            icon: Some("🔫".to_string()),
            game_count: 8,
        },
        Category {
            id: "mmorpg".to_string(),
            name: "MMORPG".to_string(),
            slug: "mmorpg".to_string(),
            icon: Some("⚔️".to_string()),
            game_count: 6,
        },
        Category {
            id: "fps".to_string(),
            name: "FPS".to_string(),
            slug: "fps".to_string(),
            icon: Some("🎯".to_string()),
            game_count: 4,
        },
        Category {
            id: "card-game".to_string(),
            name: "Card Game".to_string(),
            slug: "card-game".to_string(),
            icon: Some("🃏".to_string()),
            game_count: 3,
        },
    ];

    Ok(Json(ApiResponse {
        success: true,
        data: Some(categories),
        message: None,
    }))
}

pub async fn get_products(
    State(state): State<AppState>,
    Query(query): Query<ProductQuery>,
) -> Result<Json<ApiResponse<Vec<Product>>>, StatusCode> {
    match db::get_products(&state.db, query.game_id).await {
        Ok(products) => Ok(Json(ApiResponse {
            success: true,
            data: Some(products),
            message: None,
        })),
        Err(_) => Err(StatusCode::INTERNAL_SERVER_ERROR),
    }
}

pub async fn get_product_by_id(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<ApiResponse<Product>>, StatusCode> {
    match db::get_product_by_id(&state.db, &id).await {
        Ok(Some(product)) => Ok(Json(ApiResponse {
            success: true,
            data: Some(product),
            message: None,
        })),
        Ok(None) => Err(StatusCode::NOT_FOUND),
        Err(_) => Err(StatusCode::INTERNAL_SERVER_ERROR),
    }
}

pub async fn create_order(
    State(state): State<AppState>,
    Json(payload): Json<CreateOrderRequest>,
) -> Result<Json<ApiResponse<Order>>, StatusCode> {
    let order = Order {
        id: Uuid::new_v4(),
        customer_email: payload.customer_email,
        customer_whatsapp: payload.customer_whatsapp,
        items: payload
            .items
            .iter()
            .map(|item| OrderItem {
                product_id: item.product_id.clone(),
                product_name: item.product_name.clone(),
                quantity: item.quantity,
                price: item.price,
            })
            .collect(),
        total_amount: payload.items.iter().map(|i| i.price * i.quantity as f64).sum(),
        status: OrderStatus::Pending,
        payment_method: payload.payment_method,
        game_account_id: payload.game_account_id,
        created_at: chrono::Utc::now(),
    };

    match db::create_order(&state.db, &order).await {
        Ok(_) => Ok(Json(ApiResponse {
            success: true,
            data: Some(order),
            message: Some("Order created successfully".to_string()),
        })),
        Err(_) => Err(StatusCode::INTERNAL_SERVER_ERROR),
    }
}

pub async fn get_order(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<Json<ApiResponse<Order>>, StatusCode> {
    match db::get_order_by_id(&state.db, &id).await {
        Ok(Some(order)) => Ok(Json(ApiResponse {
            success: true,
            data: Some(order),
            message: None,
        })),
        Ok(None) => Err(StatusCode::NOT_FOUND),
        Err(_) => Err(StatusCode::INTERNAL_SERVER_ERROR),
    }
}
