use yew::prelude::*;
use super::{navbar::Navbar, footer::Footer};

#[derive(Properties, PartialEq)]
pub struct LayoutProps {
    pub children: Html,
}

#[function_component(Layout)]
pub fn layout(props: &LayoutProps) -> Html {
    html! {
        <div class="min-h-screen flex flex-col bg-gray-50">
            <Navbar />
            <main class="flex-grow">
                { props.children.clone() }
            </main>
            <Footer />
        </div>
    }
}
