use yew::prelude::*;
use gloo::storage::{LocalStorage, Storage};
use frontend::services::auth::AuthService;
use frontend::components::login::Login;
use frontend::components::boards::Boards;

pub enum Page {
    Login,
    Boards,
}

pub struct App {
    page: Page,
}

impl Component for App {
    type Message = (); // no state changes for now
    type Properties = (); // not used

    fn create(_ctx: &Context<Self>) -> Self {
        let token = AuthService::get_token();
        let page = if token.is_some() { Page::Boards } else { Page::Login };
        Self { page }
    }

    fn view(&self, ctx: &Context<Self>) -> Html {
        match self.page {
            Page::Login => html! {
                <Login on_logged_in={Callback::from(move |_| {
                    // after login, switch to boards
                    ctx.link().send_message(());
                })} />
            },
            Page::Boards => html! {<Boards />},
        }
    }

    fn update(&mut self, _ctx: &Context<Self>, _msg: Self::Message) -> bool {
        let token = AuthService::get_token();
        self.page = if token.is_some() { Page::Boards } else { Page::Login };
        true
    }
}
