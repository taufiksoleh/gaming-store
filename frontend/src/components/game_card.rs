use yew::prelude::*;
use yew_router::prelude::*;
use shared::Game;
use crate::Route;

#[derive(Properties, PartialEq)]
pub struct GameCardProps {
    pub game: Game,
}

#[function_component(GameCard)]
pub fn game_card(props: &GameCardProps) -> Html {
    let navigator = use_navigator().unwrap();
    let game = props.game.clone();

    let onclick = {
        let navigator = navigator.clone();
        let game_id = game.id.clone();
        Callback::from(move |e: MouseEvent| {
            e.prevent_default();
            navigator.push(&Route::Products { game_id: game_id.clone() });
        })
    };

    html! {
        <div onclick={onclick} class="group cursor-pointer bg-white rounded-xl shadow-md overflow-hidden hover:shadow-xl transition-all duration-300 transform hover:-translate-y-1">
            <div class="relative h-48 overflow-hidden">
                <img
                    src={game.image_url.clone()}
                    alt={game.name.clone()}
                    class="w-full h-full object-cover group-hover:scale-110 transition-transform duration-300"
                />
                {if game.is_popular {
                    html! {
                        <span class="absolute top-2 right-2 bg-red-500 text-white text-xs font-bold px-2 py-1 rounded-full">
                            {"Popular"}
                        </span>
                    }
                } else {
                    html! {}
                }}
            </div>
            <div class="p-4">
                <h3 class="text-lg font-bold text-gray-900 mb-1">{&game.name}</h3>
                <p class="text-sm text-gray-500 mb-2">{&game.category}</p>
                {if let Some(publisher) = &game.publisher {
                    html! {
                        <p class="text-xs text-gray-400">
                            <span class="font-semibold">{"Publisher: "}</span>
                            {publisher}
                        </p>
                    }
                } else {
                    html! {}
                }}
            </div>
        </div>
    }
}
