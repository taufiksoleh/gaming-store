use yew::prelude::*;
use wasm_bindgen_futures::spawn_local;
use shared::Product;
use crate::services::{api, cart};

#[derive(Properties, PartialEq)]
pub struct ProductDetailProps {
    pub id: String,
}

#[function_component(ProductDetail)]
pub fn product_detail(props: &ProductDetailProps) -> Html {
    let product = use_state(|| None::<Product>);
    let loading = use_state(|| true);
    let quantity = use_state(|| 1);

    // Fetch product details
    {
        let product = product.clone();
        let loading = loading.clone();
        let product_id = props.id.clone();

        use_effect_with(props.id.clone(), move |_| {
            spawn_local(async move {
                if let Ok(prod) = api::fetch_product_by_id(&product_id).await {
                    product.set(Some(prod));
                }
                loading.set(false);
            });
            || ()
        });
    }

    let increment = {
        let quantity = quantity.clone();
        Callback::from(move |_: MouseEvent| {
            quantity.set(*quantity + 1);
        })
    };

    let decrement = {
        let quantity = quantity.clone();
        Callback::from(move |_: MouseEvent| {
            if *quantity > 1 {
                quantity.set(*quantity - 1);
            }
        })
    };

    let format_price = |price: f64| {
        format!("Rp {:.0}", price)
            .chars()
            .rev()
            .collect::<Vec<_>>()
            .chunks(3)
            .map(|chunk| chunk.iter().collect::<String>())
            .collect::<Vec<_>>()
            .join(".")
            .chars()
            .rev()
            .collect::<String>()
    };

    if *loading {
        return html! {
            <div class="flex items-center justify-center min-h-screen">
                <div class="text-center">
                    <div class="inline-block animate-spin rounded-full h-16 w-16 border-t-2 border-b-2 border-blue-600"></div>
                    <p class="mt-4 text-gray-600">{"Loading product..."}</p>
                </div>
            </div>
        };
    }

    if let Some(prod) = (*product).clone() {
        let add_to_cart = {
            let prod = prod.clone();
            let qty = *quantity;
            Callback::from(move |_: MouseEvent| {
                let cart_item = shared::CartItem {
                    product_id: prod.id.clone(),
                    product_name: prod.name.clone(),
                    game_name: prod.game_name.clone(),
                    quantity: qty,
                    price: prod.price,
                    image_url: prod.image_url.clone(),
                };
                cart::add_to_cart(cart_item);
                web_sys::window()
                    .unwrap()
                    .alert_with_message(&format!("Added {} items to cart!", qty))
                    .unwrap();
            })
        };

        html! {
            <div class="min-h-screen bg-gray-50 py-8">
                <div class="max-w-7xl mx-auto px-4 sm:px-6 lg:px-8">
                    <div class="bg-white rounded-xl shadow-lg overflow-hidden">
                        <div class="grid grid-cols-1 lg:grid-cols-2 gap-8 p-8">
                            // Product Image
                            <div class="relative">
                                <img
                                    src={prod.image_url.clone()}
                                    alt={prod.name.clone()}
                                    class="w-full h-96 object-cover rounded-lg"
                                />
                                {if prod.is_featured {
                                    html! {
                                        <span class="absolute top-4 right-4 bg-yellow-500 text-white text-sm font-bold px-3 py-1 rounded-full">
                                            {"Featured"}
                                        </span>
                                    }
                                } else {
                                    html! {}
                                }}
                            </div>

                            // Product Info
                            <div>
                                <div class="mb-4">
                                    <span class="text-sm text-blue-600 font-semibold">{&prod.game_name}</span>
                                    <h1 class="text-3xl font-bold text-gray-900 mt-2">{&prod.name}</h1>
                                </div>

                                <div class="flex items-baseline space-x-3 mb-6">
                                    <span class="text-3xl font-bold text-blue-600">{format_price(prod.price)}</span>
                                    {if let Some(original) = prod.original_price {
                                        html! {
                                            <>
                                                <span class="text-xl text-gray-400 line-through">{format_price(original)}</span>
                                                <span class="bg-red-500 text-white text-sm font-bold px-2 py-1 rounded">
                                                    {format!("-{}%", ((original - prod.price) / original * 100.0) as i32)}
                                                </span>
                                            </>
                                        }
                                    } else {
                                        html! {}
                                    }}
                                </div>

                                <div class="mb-6">
                                    <h3 class="text-lg font-semibold mb-2">{"Description"}</h3>
                                    <p class="text-gray-700">{&prod.description}</p>
                                </div>

                                <div class="mb-6">
                                    <span class={if prod.stock > 10 {
                                        "inline-flex items-center px-3 py-1 rounded-full text-sm font-medium bg-green-100 text-green-800"
                                    } else {
                                        "inline-flex items-center px-3 py-1 rounded-full text-sm font-medium bg-yellow-100 text-yellow-800"
                                    }}>
                                        {format!("Stock: {}", prod.stock)}
                                    </span>
                                </div>

                                // Quantity Selector
                                <div class="mb-6">
                                    <label class="block text-sm font-medium text-gray-700 mb-2">{"Quantity"}</label>
                                    <div class="flex items-center space-x-4">
                                        <button
                                            onclick={decrement}
                                            class="w-10 h-10 rounded-lg bg-gray-200 hover:bg-gray-300 flex items-center justify-center font-bold"
                                        >
                                            {"-"}
                                        </button>
                                        <span class="text-xl font-bold w-12 text-center">{*quantity}</span>
                                        <button
                                            onclick={increment}
                                            class="w-10 h-10 rounded-lg bg-gray-200 hover:bg-gray-300 flex items-center justify-center font-bold"
                                        >
                                            {"+"}
                                        </button>
                                    </div>
                                </div>

                                // Total Price
                                <div class="mb-6 p-4 bg-gray-50 rounded-lg">
                                    <div class="flex justify-between items-center">
                                        <span class="text-lg font-medium">{"Total:"}</span>
                                        <span class="text-2xl font-bold text-blue-600">
                                            {format_price(prod.price * (*quantity) as f64)}
                                        </span>
                                    </div>
                                </div>

                                // Action Buttons
                                <div class="flex space-x-4">
                                    <button
                                        onclick={add_to_cart}
                                        class="flex-1 bg-blue-600 hover:bg-blue-700 text-white font-bold py-3 px-6 rounded-lg transition-colors"
                                    >
                                        {"Add to Cart"}
                                    </button>
                                    <button class="flex-1 bg-green-600 hover:bg-green-700 text-white font-bold py-3 px-6 rounded-lg transition-colors">
                                        {"Buy Now"}
                                    </button>
                                </div>
                            </div>
                        </div>
                    </div>
                </div>
            </div>
        }
    } else {
        html! {
            <div class="flex items-center justify-center min-h-screen">
                <div class="text-center">
                    <div class="text-6xl mb-4">{"❌"}</div>
                    <h3 class="text-xl font-semibold text-gray-700 mb-2">{"Product not found"}</h3>
                    <p class="text-gray-500">{"The product you're looking for doesn't exist"}</p>
                </div>
            </div>
        }
    }
}
