use yew::prelude::*;
use yew_router::prelude::*;
use crate::Route;

#[function_component(Navbar)]
pub fn navbar() -> Html {
    let navigator = use_navigator().unwrap();

    let go_home = {
        let navigator = navigator.clone();
        Callback::from(move |e: MouseEvent| {
            e.prevent_default();
            navigator.push(&Route::Home);
        })
    };

    let go_cart = {
        let navigator = navigator.clone();
        Callback::from(move |e: MouseEvent| {
            e.prevent_default();
            navigator.push(&Route::Cart);
        })
    };

    html! {
        <nav class="bg-white shadow-lg sticky top-0 z-50">
            <div class="max-w-7xl mx-auto px-4 sm:px-6 lg:px-8">
                <div class="flex justify-between items-center h-16">
                    <div class="flex items-center">
                        <a href="/" onclick={go_home} class="flex items-center space-x-2">
                            <span class="text-2xl">{"🎮"}</span>
                            <span class="text-xl font-bold text-gray-900">{"GameStore"}</span>
                        </a>
                    </div>

                    <div class="hidden md:flex items-center space-x-8">
                        <a href="/" class="text-gray-700 hover:text-blue-600 font-medium">{"Home"}</a>
                        <a href="#games" class="text-gray-700 hover:text-blue-600 font-medium">{"Games"}</a>
                        <a href="#popular" class="text-gray-700 hover:text-blue-600 font-medium">{"Popular"}</a>
                        <a href="#contact" class="text-gray-700 hover:text-blue-600 font-medium">{"Contact"}</a>
                    </div>

                    <div class="flex items-center space-x-4">
                        <button onclick={go_cart} class="relative p-2 text-gray-700 hover:text-blue-600">
                            <svg class="w-6 h-6" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                                <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M3 3h2l.4 2M7 13h10l4-8H5.4M7 13L5.4 5M7 13l-2.293 2.293c-.63.63-.184 1.707.707 1.707H17m0 0a2 2 0 100 4 2 2 0 000-4zm-8 2a2 2 0 11-4 0 2 2 0 014 0z" />
                            </svg>
                            <span class="absolute top-0 right-0 inline-flex items-center justify-center px-2 py-1 text-xs font-bold leading-none text-white transform translate-x-1/2 -translate-y-1/2 bg-red-600 rounded-full">{"0"}</span>
                        </button>
                    </div>
                </div>
            </div>
        </nav>
    }
}
