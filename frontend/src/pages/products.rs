use yew::prelude::*;
use wasm_bindgen_futures::spawn_local;
use shared::Product;
use crate::components::product_card::ProductCard;
use crate::services::{api, cart};

#[derive(Properties, PartialEq)]
pub struct ProductListProps {
    pub game_id: String,
}

#[function_component(ProductList)]
pub fn product_list(props: &ProductListProps) -> Html {
    let products = use_state(Vec::<Product>::new);
    let loading = use_state(|| true);
    let game_name = use_state(|| String::new());

    // Fetch products
    {
        let products = products.clone();
        let loading = loading.clone();
        let game_name = game_name.clone();
        let game_id = props.game_id.clone();

        use_effect_with(props.game_id.clone(), move |_| {
            spawn_local(async move {
                if let Ok(prods) = api::fetch_products(Some(game_id.clone())).await {
                    if let Some(first) = prods.first() {
                        game_name.set(first.game_name.clone());
                    }
                    products.set(prods);
                }
                loading.set(false);
            });
            || ()
        });
    }

    let on_add_to_cart = Callback::from(|product: Product| {
        let cart_item = shared::CartItem {
            product_id: product.id.clone(),
            product_name: product.name.clone(),
            game_name: product.game_name.clone(),
            quantity: 1,
            price: product.price,
            image_url: product.image_url.clone(),
        };
        cart::add_to_cart(cart_item);
        web_sys::window()
            .unwrap()
            .alert_with_message("Product added to cart!")
            .unwrap();
    });

    if *loading {
        return html! {
            <div class="flex items-center justify-center min-h-screen">
                <div class="text-center">
                    <div class="inline-block animate-spin rounded-full h-16 w-16 border-t-2 border-b-2 border-blue-600"></div>
                    <p class="mt-4 text-gray-600">{"Loading products..."}</p>
                </div>
            </div>
        };
    }

    html! {
        <div class="min-h-screen bg-gray-50 py-8">
            <div class="max-w-7xl mx-auto px-4 sm:px-6 lg:px-8">
                // Header
                <div class="mb-8">
                    <h1 class="text-3xl font-bold text-gray-900 mb-2">{&*game_name}</h1>
                    <p class="text-gray-600">{format!("{} products available", products.len())}</p>
                </div>

                // Products Grid
                {if products.is_empty() {
                    html! {
                        <div class="text-center py-16">
                            <div class="text-6xl mb-4">{"📦"}</div>
                            <h3 class="text-xl font-semibold text-gray-700 mb-2">{"No products found"}</h3>
                            <p class="text-gray-500">{"Check back later for new products"}</p>
                        </div>
                    }
                } else {
                    html! {
                        <div class="grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-4 gap-6">
                            {for (*products).iter().map(|product| {
                                html! {
                                    <ProductCard
                                        product={product.clone()}
                                        on_add_to_cart={on_add_to_cart.clone()}
                                    />
                                }
                            })}
                        </div>
                    }
                }}
            </div>
        </div>
    }
}
