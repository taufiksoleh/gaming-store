mod components;
mod pages;
mod services;

use yew::prelude::*;
use yew_router::prelude::*;

use pages::{home::Home, products::ProductList, product_detail::ProductDetail, cart::Cart, checkout::Checkout};

#[derive(Clone, Routable, PartialEq)]
enum Route {
    #[at("/")]
    Home,
    #[at("/products/:game_id")]
    Products { game_id: String },
    #[at("/product/:id")]
    ProductDetail { id: String },
    #[at("/cart")]
    Cart,
    #[at("/checkout")]
    Checkout,
    #[not_found]
    #[at("/404")]
    NotFound,
}

fn switch(routes: Route) -> Html {
    match routes {
        Route::Home => html! { <Home /> },
        Route::Products { game_id } => html! { <ProductList game_id={game_id} /> },
        Route::ProductDetail { id } => html! { <ProductDetail id={id} /> },
        Route::Cart => html! { <Cart /> },
        Route::Checkout => html! { <Checkout /> },
        Route::NotFound => html! { <h1>{ "404 - Page Not Found" }</h1> },
    }
}

#[function_component(App)]
fn app() -> Html {
    html! {
        <BrowserRouter>
            <components::layout::Layout>
                <Switch<Route> render={switch} />
            </components::layout::Layout>
        </BrowserRouter>
    }
}

fn main() {
    yew::Renderer::<App>::new().render();
}
