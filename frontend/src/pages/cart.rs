use yew::prelude::*;
use yew_router::prelude::*;
use shared::CartItem;
use crate::services::cart;
use crate::Route;

#[function_component(Cart)]
pub fn cart() -> Html {
    let cart_items = use_state(|| cart::get_cart());
    let force_update = use_force_update();
    let navigator = use_navigator().unwrap();

    let update_quantity = {
        let cart_items = cart_items.clone();
        let force_update = force_update.clone();
        Callback::from(move |(product_id, quantity): (String, i32)| {
            cart::update_quantity(&product_id, quantity);
            cart_items.set(cart::get_cart());
            force_update.force_update();
        })
    };

    let remove_item = {
        let cart_items = cart_items.clone();
        let force_update = force_update.clone();
        Callback::from(move |product_id: String| {
            cart::remove_from_cart(&product_id);
            cart_items.set(cart::get_cart());
            force_update.force_update();
        })
    };

    let go_to_checkout = {
        let navigator = navigator.clone();
        Callback::from(move |_: MouseEvent| {
            navigator.push(&Route::Checkout);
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

    let total = cart::get_cart_total();

    html! {
        <div class="min-h-screen bg-gray-50 py-8">
            <div class="max-w-7xl mx-auto px-4 sm:px-6 lg:px-8">
                <h1 class="text-3xl font-bold text-gray-900 mb-8">{"Shopping Cart"}</h1>

                {if cart_items.is_empty() {
                    html! {
                        <div class="bg-white rounded-lg shadow-md p-12 text-center">
                            <div class="text-6xl mb-4">{"🛒"}</div>
                            <h3 class="text-xl font-semibold text-gray-700 mb-2">{"Your cart is empty"}</h3>
                            <p class="text-gray-500 mb-6">{"Add some products to get started"}</p>
                            <a href="/" class="inline-block bg-blue-600 hover:bg-blue-700 text-white font-bold py-3 px-6 rounded-lg transition-colors">
                                {"Browse Products"}
                            </a>
                        </div>
                    }
                } else {
                    html! {
                        <div class="grid grid-cols-1 lg:grid-cols-3 gap-8">
                            // Cart Items
                            <div class="lg:col-span-2 space-y-4">
                                {for (*cart_items).iter().map(|item| {
                                    let item_total = item.price * item.quantity as f64;
                                    let product_id = item.product_id.clone();

                                    html! {
                                        <div class="bg-white rounded-lg shadow-md p-6">
                                            <div class="flex items-center space-x-4">
                                                <img
                                                    src={item.image_url.clone()}
                                                    alt={item.product_name.clone()}
                                                    class="w-24 h-24 object-cover rounded-lg"
                                                />
                                                <div class="flex-1">
                                                    <h3 class="text-lg font-bold text-gray-900">{&item.product_name}</h3>
                                                    <p class="text-sm text-gray-500">{&item.game_name}</p>
                                                    <p class="text-lg font-bold text-blue-600 mt-2">{format_price(item.price)}</p>
                                                </div>
                                                <div class="flex flex-col items-end space-y-4">
                                                    <button
                                                        onclick={
                                                            let remove_item = remove_item.clone();
                                                            let product_id = product_id.clone();
                                                            Callback::from(move |_: MouseEvent| {
                                                                remove_item.emit(product_id.clone());
                                                            })
                                                        }
                                                        class="text-red-600 hover:text-red-700"
                                                    >
                                                        {"Remove"}
                                                    </button>
                                                    <div class="flex items-center space-x-2">
                                                        <button
                                                            onclick={
                                                                let update_quantity = update_quantity.clone();
                                                                let product_id = product_id.clone();
                                                                let quantity = item.quantity;
                                                                Callback::from(move |_: MouseEvent| {
                                                                    update_quantity.emit((product_id.clone(), quantity - 1));
                                                                })
                                                            }
                                                            class="w-8 h-8 rounded bg-gray-200 hover:bg-gray-300 flex items-center justify-center"
                                                        >
                                                            {"-"}
                                                        </button>
                                                        <span class="w-12 text-center font-bold">{item.quantity}</span>
                                                        <button
                                                            onclick={
                                                                let update_quantity = update_quantity.clone();
                                                                let product_id = product_id.clone();
                                                                let quantity = item.quantity;
                                                                Callback::from(move |_: MouseEvent| {
                                                                    update_quantity.emit((product_id.clone(), quantity + 1));
                                                                })
                                                            }
                                                            class="w-8 h-8 rounded bg-gray-200 hover:bg-gray-300 flex items-center justify-center"
                                                        >
                                                            {"+"}
                                                        </button>
                                                    </div>
                                                    <p class="text-lg font-bold">{format_price(item_total)}</p>
                                                </div>
                                            </div>
                                        </div>
                                    }
                                })}
                            </div>

                            // Order Summary
                            <div class="lg:col-span-1">
                                <div class="bg-white rounded-lg shadow-md p-6 sticky top-20">
                                    <h2 class="text-xl font-bold mb-4">{"Order Summary"}</h2>
                                    <div class="space-y-3 mb-6">
                                        <div class="flex justify-between">
                                            <span class="text-gray-600">{"Subtotal"}</span>
                                            <span class="font-semibold">{format_price(total)}</span>
                                        </div>
                                        <div class="flex justify-between">
                                            <span class="text-gray-600">{"Tax"}</span>
                                            <span class="font-semibold">{"Rp 0"}</span>
                                        </div>
                                        <div class="border-t pt-3 flex justify-between">
                                            <span class="text-lg font-bold">{"Total"}</span>
                                            <span class="text-lg font-bold text-blue-600">{format_price(total)}</span>
                                        </div>
                                    </div>
                                    <button
                                        onclick={go_to_checkout}
                                        class="w-full bg-blue-600 hover:bg-blue-700 text-white font-bold py-3 px-6 rounded-lg transition-colors"
                                    >
                                        {"Proceed to Checkout"}
                                    </button>
                                </div>
                            </div>
                        </div>
                    }
                }}
            </div>
        </div>
    }
}
