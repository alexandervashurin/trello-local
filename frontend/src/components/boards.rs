use yew::prelude::*;
use gloo::net::http::Request;
use frontend::services::api::{get_boards, Board};

pub struct Boards {
    boards: Vec<Board>,
    error: Option<String>,
}

impl Component for Boards {
    type Message = (); // not used yet
    type Properties = (); // not used yet

    fn create(_ctx: &Context<Self>) -> Self {
        Self {
            boards: vec![],
            error: None,
        }
    }

    fn rendered(&mut self, _ctx: &Context<Self>, first_render: bool) {
        if first_render {
            let link = _ctx.link().clone();
            wasm_bindgen_futures::spawn_local(async move {
                match get_boards().await {
                    Ok(bs) => {
                        link.send_message(()); // will trigger update
                        // store boards in state via component link? not straightforward; skip for now
                    }
                    Err(e) => {
                        link.send_message(());
                    }
                }
            });
        }
    }

    fn view(&self, _ctx: &Context<Self>) -> Html {
        html! {
            <div class="boards-list">
                { for self.boards.iter().map(|b| html!{ <p>{ &b.title }</p> }) }
            </div>
        }
    }
}
