use yew::prelude::*;
use wasm_bindgen_futures::spawn_local;
use shared::CreateOrderRequest;
use crate::services::{api, cart};
use web_sys::HtmlInputElement;

#[function_component(Checkout)]
pub fn checkout() -> Html {
    let cart_items = use_state(|| cart::get_cart());
    let email = use_state(String::new);
    let whatsapp = use_state(String::new);
    let game_account_id = use_state(String::new);
    let payment_method = use_state(|| "bank_transfer".to_string());
    let is_submitting = use_state(|| false);

    let on_email_change = {
        let email = email.clone();
        Callback::from(move |e: Event| {
            let input: HtmlInputElement = e.target_unchecked_into();
            email.set(input.value());
        })
    };

    let on_whatsapp_change = {
        let whatsapp = whatsapp.clone();
        Callback::from(move |e: Event| {
            let input: HtmlInputElement = e.target_unchecked_into();
            whatsapp.set(input.value());
        })
    };

    let on_account_change = {
        let game_account_id = game_account_id.clone();
        Callback::from(move |e: Event| {
            let input: HtmlInputElement = e.target_unchecked_into();
            game_account_id.set(input.value());
        })
    };

    let on_payment_change = {
        let payment_method = payment_method.clone();
        Callback::from(move |e: Event| {
            let input: HtmlInputElement = e.target_unchecked_into();
            payment_method.set(input.value());
        })
    };

    let on_submit = {
        let email = email.clone();
        let whatsapp = whatsapp.clone();
        let game_account_id = game_account_id.clone();
        let payment_method = payment_method.clone();
        let cart_items = cart_items.clone();
        let is_submitting = is_submitting.clone();

        Callback::from(move |e: SubmitEvent| {
            e.prevent_default();

            if (*email).is_empty() || (*whatsapp).is_empty() || (*game_account_id).is_empty() {
                web_sys::window()
                    .unwrap()
                    .alert_with_message("Please fill in all fields")
                    .unwrap();
                return;
            }

            let request = CreateOrderRequest {
                customer_email: (*email).clone(),
                customer_whatsapp: (*whatsapp).clone(),
                game_account_id: (*game_account_id).clone(),
                payment_method: (*payment_method).clone(),
                items: (*cart_items).clone(),
            };

            is_submitting.set(true);

            spawn_local(async move {
                match api::create_order(request).await {
                    Ok(order) => {
                        cart::clear_cart();
                        web_sys::window()
                            .unwrap()
                            .alert_with_message(&format!("Order created successfully! Order ID: {}", order.id))
                            .unwrap();
                        web_sys::window()
                            .unwrap()
                            .location()
                            .set_href("/")
                            .unwrap();
                    }
                    Err(_) => {
                        web_sys::window()
                            .unwrap()
                            .alert_with_message("Failed to create order. Please try again.")
                            .unwrap();
                        is_submitting.set(false);
                    }
                }
            });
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

    if cart_items.is_empty() {
        return html! {
            <div class="min-h-screen bg-gray-50 flex items-center justify-center py-8">
                <div class="bg-white rounded-lg shadow-md p-12 text-center max-w-md">
                    <div class="text-6xl mb-4">{"🛒"}</div>
                    <h3 class="text-xl font-semibold text-gray-700 mb-2">{"Your cart is empty"}</h3>
                    <p class="text-gray-500 mb-6">{"Add some products before checkout"}</p>
                    <a href="/" class="inline-block bg-blue-600 hover:bg-blue-700 text-white font-bold py-3 px-6 rounded-lg transition-colors">
                        {"Browse Products"}
                    </a>
                </div>
            </div>
        };
    }

    html! {
        <div class="min-h-screen bg-gray-50 py-8">
            <div class="max-w-5xl mx-auto px-4 sm:px-6 lg:px-8">
                <h1 class="text-3xl font-bold text-gray-900 mb-8">{"Checkout"}</h1>

                <form onsubmit={on_submit} class="grid grid-cols-1 lg:grid-cols-3 gap-8">
                    // Form Section
                    <div class="lg:col-span-2 space-y-6">
                        // Customer Information
                        <div class="bg-white rounded-lg shadow-md p-6">
                            <h2 class="text-xl font-bold mb-4">{"Customer Information"}</h2>
                            <div class="space-y-4">
                                <div>
                                    <label class="block text-sm font-medium text-gray-700 mb-2">
                                        {"Email Address"}
                                    </label>
                                    <input
                                        type="email"
                                        required={true}
                                        onchange={on_email_change}
                                        class="w-full px-4 py-2 border border-gray-300 rounded-lg focus:ring-2 focus:ring-blue-600 focus:border-transparent"
                                        placeholder="your.email@example.com"
                                    />
                                </div>
                                <div>
                                    <label class="block text-sm font-medium text-gray-700 mb-2">
                                        {"WhatsApp Number"}
                                    </label>
                                    <input
                                        type="tel"
                                        required={true}
                                        onchange={on_whatsapp_change}
                                        class="w-full px-4 py-2 border border-gray-300 rounded-lg focus:ring-2 focus:ring-blue-600 focus:border-transparent"
                                        placeholder="+62 812-3456-7890"
                                    />
                                </div>
                                <div>
                                    <label class="block text-sm font-medium text-gray-700 mb-2">
                                        {"Game Account ID / Username"}
                                    </label>
                                    <input
                                        type="text"
                                        required={true}
                                        onchange={on_account_change}
                                        class="w-full px-4 py-2 border border-gray-300 rounded-lg focus:ring-2 focus:ring-blue-600 focus:border-transparent"
                                        placeholder="Enter your game ID"
                                    />
                                </div>
                            </div>
                        </div>

                        // Payment Method
                        <div class="bg-white rounded-lg shadow-md p-6">
                            <h2 class="text-xl font-bold mb-4">{"Payment Method"}</h2>
                            <div class="space-y-3">
                                <label class="flex items-center p-4 border-2 border-gray-200 rounded-lg cursor-pointer hover:border-blue-600">
                                    <input
                                        type="radio"
                                        name="payment"
                                        value="bank_transfer"
                                        checked={*payment_method == "bank_transfer"}
                                        onchange={on_payment_change.clone()}
                                        class="w-4 h-4 text-blue-600"
                                    />
                                    <span class="ml-3 flex-1 font-medium">{"Bank Transfer"}</span>
                                    <span class="text-sm text-gray-500">{"BCA, Mandiri, BNI"}</span>
                                </label>
                                <label class="flex items-center p-4 border-2 border-gray-200 rounded-lg cursor-pointer hover:border-blue-600">
                                    <input
                                        type="radio"
                                        name="payment"
                                        value="e_wallet"
                                        checked={*payment_method == "e_wallet"}
                                        onchange={on_payment_change.clone()}
                                        class="w-4 h-4 text-blue-600"
                                    />
                                    <span class="ml-3 flex-1 font-medium">{"E-Wallet"}</span>
                                    <span class="text-sm text-gray-500">{"GoPay, OVO, Dana"}</span>
                                </label>
                                <label class="flex items-center p-4 border-2 border-gray-200 rounded-lg cursor-pointer hover:border-blue-600">
                                    <input
                                        type="radio"
                                        name="payment"
                                        value="qris"
                                        checked={*payment_method == "qris"}
                                        onchange={on_payment_change}
                                        class="w-4 h-4 text-blue-600"
                                    />
                                    <span class="ml-3 flex-1 font-medium">{"QRIS"}</span>
                                    <span class="text-sm text-gray-500">{"Scan & Pay"}</span>
                                </label>
                            </div>
                        </div>
                    </div>

                    // Order Summary
                    <div class="lg:col-span-1">
                        <div class="bg-white rounded-lg shadow-md p-6 sticky top-20">
                            <h2 class="text-xl font-bold mb-4">{"Order Summary"}</h2>
                            <div class="space-y-3 mb-6 max-h-64 overflow-y-auto">
                                {for (*cart_items).iter().map(|item| {
                                    html! {
                                        <div class="flex justify-between text-sm">
                                            <span class="text-gray-600">{format!("{}x {}", item.quantity, &item.product_name)}</span>
                                            <span class="font-semibold">{format_price(item.price * item.quantity as f64)}</span>
                                        </div>
                                    }
                                })}
                            </div>
                            <div class="border-t pt-4 space-y-3">
                                <div class="flex justify-between">
                                    <span class="text-gray-600">{"Subtotal"}</span>
                                    <span class="font-semibold">{format_price(total)}</span>
                                </div>
                                <div class="flex justify-between">
                                    <span class="text-gray-600">{"Fee"}</span>
                                    <span class="font-semibold">{"Rp 0"}</span>
                                </div>
                                <div class="border-t pt-3 flex justify-between">
                                    <span class="text-lg font-bold">{"Total"}</span>
                                    <span class="text-lg font-bold text-blue-600">{format_price(total)}</span>
                                </div>
                            </div>
                            <button
                                type="submit"
                                disabled={*is_submitting}
                                class="w-full mt-6 bg-blue-600 hover:bg-blue-700 disabled:bg-gray-400 text-white font-bold py-3 px-6 rounded-lg transition-colors"
                            >
                                {if *is_submitting {
                                    "Processing..."
                                } else {
                                    "Place Order"
                                }}
                            </button>
                        </div>
                    </div>
                </form>
            </div>
        </div>
    }
}
