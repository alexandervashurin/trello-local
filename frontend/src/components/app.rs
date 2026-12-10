use yew::prelude::*;
use frontend::components::login::Login;

pub enum Page {
    Login,
    Boards,
}

pub struct App {
    page: Page,
}

impl Component for App {
    type Message = ();
    type Properties = ();

    fn create(_ctx: &Context<Self>) -> Self {
        Self { page: Page::Login }
    }

    fn view(&self, ctx: &Context<Self>) -> Html {
        match self.page {
            Page::Login => html! {<Login on_logged_in={Callback::from(move |_| ctx.link().send_message(()))} />},
            Page::Boards => html! {<div>{"Boards list – пока пусто"}</div>},
        }
    }

    fn update(&mut self, _ctx: &Context<Self>, _msg: Self::Message) -> bool {
        self.page = Page::Boards;
        true
    }
}
