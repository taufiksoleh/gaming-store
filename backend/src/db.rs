use shared::*;
use sqlx::{SqlitePool, Row};
use uuid::Uuid;

pub async fn insert_game(pool: &SqlitePool, game: &Game) -> Result<(), sqlx::Error> {
    sqlx::query(
        r#"
        INSERT INTO games (id, name, slug, category, image_url, description, publisher, is_popular)
        VALUES (?, ?, ?, ?, ?, ?, ?, ?)
        ON CONFLICT(id) DO UPDATE SET
            name = excluded.name,
            category = excluded.category,
            image_url = excluded.image_url,
            description = excluded.description,
            publisher = excluded.publisher,
            is_popular = excluded.is_popular
        "#,
    )
    .bind(&game.id)
    .bind(&game.name)
    .bind(&game.slug)
    .bind(&game.category)
    .bind(&game.image_url)
    .bind(&game.description)
    .bind(&game.publisher)
    .bind(game.is_popular)
    .execute(pool)
    .await?;
    Ok(())
}

pub async fn get_games(pool: &SqlitePool, category: Option<String>) -> Result<Vec<Game>, sqlx::Error> {
    let rows = if let Some(cat) = category {
        sqlx::query(
            r#"
            SELECT id, name, slug, category, image_url, description, publisher, is_popular
            FROM games WHERE category = ? ORDER BY is_popular DESC, name ASC
            "#,
        )
        .bind(cat)
        .fetch_all(pool)
        .await?
    } else {
        sqlx::query(
            r#"
            SELECT id, name, slug, category, image_url, description, publisher, is_popular
            FROM games ORDER BY is_popular DESC, name ASC
            "#,
        )
        .fetch_all(pool)
        .await?
    };

    let games = rows
        .iter()
        .map(|row| Game {
            id: row.get("id"),
            name: row.get("name"),
            slug: row.get("slug"),
            category: row.get("category"),
            image_url: row.get("image_url"),
            description: row.get("description"),
            publisher: row.get("publisher"),
            is_popular: row.get("is_popular"),
        })
        .collect();

    Ok(games)
}

pub async fn get_game_by_id(pool: &SqlitePool, id: &str) -> Result<Option<Game>, sqlx::Error> {
    let row = sqlx::query(
        r#"
        SELECT id, name, slug, category, image_url, description, publisher, is_popular
        FROM games WHERE id = ?
        "#,
    )
    .bind(id)
    .fetch_optional(pool)
    .await?;

    Ok(row.map(|r| Game {
        id: r.get("id"),
        name: r.get("name"),
        slug: r.get("slug"),
        category: r.get("category"),
        image_url: r.get("image_url"),
        description: r.get("description"),
        publisher: r.get("publisher"),
        is_popular: r.get("is_popular"),
    }))
}

pub async fn insert_product(pool: &SqlitePool, product: &Product) -> Result<(), sqlx::Error> {
    sqlx::query(
        r#"
        INSERT INTO products (id, game_id, game_name, name, description, price, original_price, stock, category, image_url, is_featured)
        VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
        ON CONFLICT(id) DO UPDATE SET
            name = excluded.name,
            description = excluded.description,
            price = excluded.price,
            original_price = excluded.original_price,
            stock = excluded.stock,
            is_featured = excluded.is_featured
        "#,
    )
    .bind(&product.id)
    .bind(&product.game_id)
    .bind(&product.game_name)
    .bind(&product.name)
    .bind(&product.description)
    .bind(product.price)
    .bind(product.original_price)
    .bind(product.stock)
    .bind(&product.category)
    .bind(&product.image_url)
    .bind(product.is_featured)
    .execute(pool)
    .await?;
    Ok(())
}

pub async fn get_products(pool: &SqlitePool, game_id: Option<String>) -> Result<Vec<Product>, sqlx::Error> {
    let rows = if let Some(gid) = game_id {
        sqlx::query(
            r#"
            SELECT id, game_id, game_name, name, description, price, original_price, stock, category, image_url, is_featured
            FROM products WHERE game_id = ? ORDER BY is_featured DESC, price ASC
            "#,
        )
        .bind(gid)
        .fetch_all(pool)
        .await?
    } else {
        sqlx::query(
            r#"
            SELECT id, game_id, game_name, name, description, price, original_price, stock, category, image_url, is_featured
            FROM products ORDER BY is_featured DESC, price ASC
            "#,
        )
        .fetch_all(pool)
        .await?
    };

    let products = rows
        .iter()
        .map(|row| Product {
            id: row.get("id"),
            game_id: row.get("game_id"),
            game_name: row.get("game_name"),
            name: row.get("name"),
            description: row.get("description"),
            price: row.get("price"),
            original_price: row.get("original_price"),
            stock: row.get("stock"),
            category: row.get("category"),
            image_url: row.get("image_url"),
            is_featured: row.get("is_featured"),
        })
        .collect();

    Ok(products)
}

pub async fn get_product_by_id(pool: &SqlitePool, id: &str) -> Result<Option<Product>, sqlx::Error> {
    let row = sqlx::query(
        r#"
        SELECT id, game_id, game_name, name, description, price, original_price, stock, category, image_url, is_featured
        FROM products WHERE id = ?
        "#,
    )
    .bind(id)
    .fetch_optional(pool)
    .await?;

    Ok(row.map(|r| Product {
        id: r.get("id"),
        game_id: r.get("game_id"),
        game_name: r.get("game_name"),
        name: r.get("name"),
        description: r.get("description"),
        price: r.get("price"),
        original_price: r.get("original_price"),
        stock: r.get("stock"),
        category: r.get("category"),
        image_url: r.get("image_url"),
        is_featured: r.get("is_featured"),
    }))
}

pub async fn create_order(pool: &SqlitePool, order: &Order) -> Result<(), sqlx::Error> {
    let status_str = serde_json::to_string(&order.status).unwrap();
    let items_json = serde_json::to_string(&order.items).unwrap();
    let id_bytes = order.id.as_bytes().to_vec();

    sqlx::query(
        r#"
        INSERT INTO orders (id, customer_email, customer_whatsapp, items, total_amount, status, payment_method, game_account_id, created_at)
        VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?)
        "#,
    )
    .bind(id_bytes)
    .bind(&order.customer_email)
    .bind(&order.customer_whatsapp)
    .bind(items_json)
    .bind(order.total_amount)
    .bind(status_str)
    .bind(&order.payment_method)
    .bind(&order.game_account_id)
    .bind(order.created_at)
    .execute(pool)
    .await?;
    Ok(())
}

pub async fn get_order_by_id(pool: &SqlitePool, id: &Uuid) -> Result<Option<Order>, sqlx::Error> {
    let id_bytes = id.as_bytes().to_vec();

    let row = sqlx::query(
        r#"
        SELECT id, customer_email, customer_whatsapp, items, total_amount, status, payment_method, game_account_id, created_at
        FROM orders WHERE id = ?
        "#,
    )
    .bind(id_bytes)
    .fetch_optional(pool)
    .await?;

    Ok(row.map(|r| {
        let items_str: String = r.get("items");
        let status_str: String = r.get("status");
        let id_bytes: Vec<u8> = r.get("id");

        let items: Vec<OrderItem> = serde_json::from_str(&items_str).unwrap();
        let status: OrderStatus = serde_json::from_str(&status_str).unwrap();

        let mut id_array = [0u8; 16];
        id_array.copy_from_slice(&id_bytes);
        let order_id = Uuid::from_bytes(id_array);

        Order {
            id: order_id,
            customer_email: r.get("customer_email"),
            customer_whatsapp: r.get("customer_whatsapp"),
            items,
            total_amount: r.get("total_amount"),
            status,
            payment_method: r.get("payment_method"),
            game_account_id: r.get("game_account_id"),
            created_at: r.get("created_at"),
        }
    }))
}
