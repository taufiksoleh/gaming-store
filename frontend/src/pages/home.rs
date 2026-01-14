use yew::prelude::*;
use wasm_bindgen_futures::spawn_local;
use shared::{Game, Category, Product};
use crate::components::{game_card::GameCard, product_card::ProductCard};
use crate::services::{api, cart};

#[function_component(Home)]
pub fn home() -> Html {
    let games = use_state(Vec::<Game>::new);
    let categories = use_state(Vec::<Category>::new);
    let featured_products = use_state(Vec::<Product>::new);
    let loading = use_state(|| true);

    // Fetch data on mount
    {
        let games = games.clone();
        let categories = categories.clone();
        let featured_products = featured_products.clone();
        let loading = loading.clone();

        use_effect_with((), move |_| {
            spawn_local(async move {
                if let Ok(g) = api::fetch_games(None).await {
                    games.set(g);
                }
                if let Ok(c) = api::fetch_categories().await {
                    categories.set(c);
                }
                if let Ok(p) = api::fetch_products(None).await {
                    let featured: Vec<Product> = p.into_iter().filter(|prod| prod.is_featured).take(8).collect();
                    featured_products.set(featured);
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
                    <p class="mt-4 text-gray-600">{"Loading..."}</p>
                </div>
            </div>
        };
    }

    html! {
        <div>
            // Hero Section
            <section class="bg-gradient-to-r from-blue-600 to-purple-600 text-white py-20">
                <div class="max-w-7xl mx-auto px-4 sm:px-6 lg:px-8">
                    <div class="text-center">
                        <h1 class="text-4xl md:text-6xl font-bold mb-4">
                            {"Welcome to GameStore"}
                        </h1>
                        <p class="text-xl md:text-2xl mb-8 text-blue-100">
                            {"Top up your favorite games instantly, fast and secure!"}
                        </p>
                        <div class="flex flex-wrap justify-center gap-4">
                            <button class="bg-white text-blue-600 font-bold py-3 px-8 rounded-lg hover:bg-blue-50 transition-colors">
                                {"Browse Games"}
                            </button>
                            <button class="border-2 border-white text-white font-bold py-3 px-8 rounded-lg hover:bg-white hover:text-blue-600 transition-colors">
                                {"How to Order"}
                            </button>
                        </div>
                    </div>
                </div>
            </section>

            // Features Section
            <section class="py-16 bg-white">
                <div class="max-w-7xl mx-auto px-4 sm:px-6 lg:px-8">
                    <div class="grid grid-cols-1 md:grid-cols-3 gap-8">
                        <div class="text-center">
                            <div class="text-5xl mb-4">{"⚡"}</div>
                            <h3 class="text-xl font-bold mb-2">{"Instant Delivery"}</h3>
                            <p class="text-gray-600">{"Get your vouchers delivered instantly after payment"}</p>
                        </div>
                        <div class="text-center">
                            <div class="text-5xl mb-4">{"🔒"}</div>
                            <h3 class="text-xl font-bold mb-2">{"Secure Payment"}</h3>
                            <p class="text-gray-600">{"Multiple secure payment methods available"}</p>
                        </div>
                        <div class="text-center">
                            <div class="text-5xl mb-4">{"💬"}</div>
                            <h3 class="text-xl font-bold mb-2">{"24/7 Support"}</h3>
                            <p class="text-gray-600">{"Customer support ready to help anytime"}</p>
                        </div>
                    </div>
                </div>
            </section>

            // Categories Section
            <section class="py-16 bg-gray-50">
                <div class="max-w-7xl mx-auto px-4 sm:px-6 lg:px-8">
                    <h2 class="text-3xl font-bold text-center mb-12">{"Browse by Category"}</h2>
                    <div class="grid grid-cols-2 md:grid-cols-5 gap-4">
                        {for (*categories).iter().map(|category| {
                            html! {
                                <div class="bg-white p-6 rounded-xl shadow-md hover:shadow-lg transition-shadow cursor-pointer text-center">
                                    <div class="text-4xl mb-2">{category.icon.as_deref().unwrap_or("🎮")}</div>
                                    <h3 class="font-bold">{&category.name}</h3>
                                    <p class="text-sm text-gray-500">{format!("{} games", category.game_count)}</p>
                                </div>
                            }
                        })}
                    </div>
                </div>
            </section>

            // Popular Games Section
            <section id="games" class="py-16 bg-white">
                <div class="max-w-7xl mx-auto px-4 sm:px-6 lg:px-8">
                    <h2 class="text-3xl font-bold text-center mb-12">{"Popular Games"}</h2>
                    <div class="grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-4 gap-6">
                        {for (*games).iter().filter(|g| g.is_popular).map(|game| {
                            html! { <GameCard game={game.clone()} /> }
                        })}
                    </div>
                </div>
            </section>

            // Featured Products Section
            <section id="popular" class="py-16 bg-gray-50">
                <div class="max-w-7xl mx-auto px-4 sm:px-6 lg:px-8">
                    <h2 class="text-3xl font-bold text-center mb-12">{"Featured Products"}</h2>
                    <div class="grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-4 gap-6">
                        {for (*featured_products).iter().map(|product| {
                            html! {
                                <ProductCard
                                    product={product.clone()}
                                    on_add_to_cart={on_add_to_cart.clone()}
                                />
                            }
                        })}
                    </div>
                </div>
            </section>

            // CTA Section
            <section class="py-20 bg-blue-600 text-white">
                <div class="max-w-7xl mx-auto px-4 sm:px-6 lg:px-8 text-center">
                    <h2 class="text-3xl font-bold mb-4">{"Ready to Top Up?"}</h2>
                    <p class="text-xl mb-8">{"Choose your game and start playing now!"}</p>
                    <button class="bg-white text-blue-600 font-bold py-3 px-8 rounded-lg hover:bg-blue-50 transition-colors">
                        {"Browse All Games"}
                    </button>
                </div>
            </section>
        </div>
    }
}
