use gloo_storage::{LocalStorage, Storage};
use shared::CartItem;

const CART_KEY: &str = "gaming_store_cart";

pub fn get_cart() -> Vec<CartItem> {
    LocalStorage::get(CART_KEY).unwrap_or_default()
}

pub fn add_to_cart(item: CartItem) {
    let mut cart = get_cart();

    if let Some(existing) = cart.iter_mut().find(|i| i.product_id == item.product_id) {
        existing.quantity += item.quantity;
    } else {
        cart.push(item);
    }

    let _ = LocalStorage::set(CART_KEY, &cart);
}

pub fn remove_from_cart(product_id: &str) {
    let mut cart = get_cart();
    cart.retain(|item| item.product_id != product_id);
    let _ = LocalStorage::set(CART_KEY, &cart);
}

pub fn update_quantity(product_id: &str, quantity: i32) {
    let mut cart = get_cart();

    if let Some(item) = cart.iter_mut().find(|i| i.product_id == product_id) {
        item.quantity = quantity;
        if item.quantity <= 0 {
            cart.retain(|i| i.product_id != product_id);
        }
    }

    let _ = LocalStorage::set(CART_KEY, &cart);
}

pub fn clear_cart() {
    let _ = LocalStorage::delete(CART_KEY);
}

pub fn get_cart_total() -> f64 {
    get_cart()
        .iter()
        .map(|item| item.price * item.quantity as f64)
        .sum()
}

pub fn get_cart_count() -> usize {
    get_cart().iter().map(|item| item.quantity as usize).sum()
}
