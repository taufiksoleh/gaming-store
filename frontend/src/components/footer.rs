use yew::prelude::*;

#[function_component(Footer)]
pub fn footer() -> Html {
    html! {
        <footer class="bg-gray-900 text-white mt-auto">
            <div class="max-w-7xl mx-auto px-4 sm:px-6 lg:px-8 py-12">
                <div class="grid grid-cols-1 md:grid-cols-4 gap-8">
                    <div>
                        <h3 class="text-lg font-bold mb-4">{"GameStore"}</h3>
                        <p class="text-gray-400 text-sm">
                            {"Your trusted gaming voucher store. Fast, secure, and reliable."}
                        </p>
                    </div>

                    <div>
                        <h4 class="text-lg font-semibold mb-4">{"Popular Games"}</h4>
                        <ul class="space-y-2 text-sm text-gray-400">
                            <li><a href="#" class="hover:text-white">{"Mobile Legends"}</a></li>
                            <li><a href="#" class="hover:text-white">{"PUBG Mobile"}</a></li>
                            <li><a href="#" class="hover:text-white">{"Free Fire"}</a></li>
                            <li><a href="#" class="hover:text-white">{"Genshin Impact"}</a></li>
                        </ul>
                    </div>

                    <div>
                        <h4 class="text-lg font-semibold mb-4">{"Quick Links"}</h4>
                        <ul class="space-y-2 text-sm text-gray-400">
                            <li><a href="#" class="hover:text-white">{"How to Order"}</a></li>
                            <li><a href="#" class="hover:text-white">{"Payment Methods"}</a></li>
                            <li><a href="#" class="hover:text-white">{"Terms & Conditions"}</a></li>
                            <li><a href="#" class="hover:text-white">{"FAQ"}</a></li>
                        </ul>
                    </div>

                    <div>
                        <h4 class="text-lg font-semibold mb-4">{"Contact Us"}</h4>
                        <ul class="space-y-2 text-sm text-gray-400">
                            <li class="flex items-center space-x-2">
                                <span>{"📧"}</span>
                                <span>{"support@gamestore.com"}</span>
                            </li>
                            <li class="flex items-center space-x-2">
                                <span>{"📱"}</span>
                                <span>{"+62 812-3456-7890"}</span>
                            </li>
                            <li class="flex items-center space-x-2">
                                <span>{"💬"}</span>
                                <span>{"WhatsApp Support"}</span>
                            </li>
                        </ul>
                    </div>
                </div>

                <div class="border-t border-gray-800 mt-8 pt-8 text-center text-sm text-gray-400">
                    <p>{"© 2024 GameStore. All rights reserved."}</p>
                </div>
            </div>
        </footer>
    }
}
