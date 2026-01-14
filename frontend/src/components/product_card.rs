use yew::prelude::*;
use yew_router::prelude::*;
use shared::Product;
use crate::Route;

#[derive(Properties, PartialEq)]
pub struct ProductCardProps {
    pub product: Product,
    pub on_add_to_cart: Callback<Product>,
}

#[function_component(ProductCard)]
pub fn product_card(props: &ProductCardProps) -> Html {
    let navigator = use_navigator().unwrap();
    let product = props.product.clone();

    let view_detail = {
        let navigator = navigator.clone();
        let product_id = product.id.clone();
        Callback::from(move |e: MouseEvent| {
            e.prevent_default();
            navigator.push(&Route::ProductDetail { id: product_id.clone() });
        })
    };

    let add_to_cart = {
        let product = product.clone();
        let callback = props.on_add_to_cart.clone();
        Callback::from(move |e: MouseEvent| {
            e.prevent_default();
            callback.emit(product.clone());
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

    html! {
        <div class="bg-white rounded-xl shadow-md overflow-hidden hover:shadow-xl transition-all duration-300">
            <div onclick={view_detail.clone()} class="cursor-pointer">
                <div class="relative h-40 overflow-hidden">
                    <img
                        src={product.image_url.clone()}
                        alt={product.name.clone()}
                        class="w-full h-full object-cover hover:scale-110 transition-transform duration-300"
                    />
                    {if product.is_featured {
                        html! {
                            <span class="absolute top-2 right-2 bg-yellow-500 text-white text-xs font-bold px-2 py-1 rounded-full">
                                {"Featured"}
                            </span>
                        }
                    } else {
                        html! {}
                    }}
                </div>
                <div class="p-4">
                    <h3 class="text-base font-bold text-gray-900 mb-1 line-clamp-2">{&product.name}</h3>
                    <p class="text-xs text-gray-500 mb-2">{&product.game_name}</p>

                    <div class="flex items-baseline space-x-2 mb-3">
                        <span class="text-lg font-bold text-blue-600">{format_price(product.price)}</span>
                        {if let Some(original) = product.original_price {
                            html! {
                                <span class="text-sm text-gray-400 line-through">{format_price(original)}</span>
                            }
                        } else {
                            html! {}
                        }}
                    </div>
                </div>
            </div>

            <div class="px-4 pb-4">
                <button
                    onclick={add_to_cart}
                    class="w-full bg-blue-600 hover:bg-blue-700 text-white font-semibold py-2 px-4 rounded-lg transition-colors duration-200"
                >
                    {"Add to Cart"}
                </button>
            </div>
        </div>
    }
}
