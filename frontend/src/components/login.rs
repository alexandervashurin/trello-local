use yew::prelude::*;
use gloo::net::http::Request;
use gloo::storage::{LocalStorage, Storage};

#[derive(Properties, PartialEq)]
pub struct Props {
    pub on_logged_in: Callback<()>,
}

pub enum Msg {
    InputUsername(String),
    InputPassword(String),
    Submit,
    Response(Result<String, anyhow::Error>),
}

pub struct Login {
    username: String,
    password: String,
    error: Option<String>,
}

impl Component for Login {
    type Message = Msg;
    type Properties = Props;

    fn create(_ctx: &Context<Self>) -> Self {
        Self {
            username: String::new(),
            password: String::new(),
            error: None,
        }
    }

    fn view(&self, ctx: &Context<Self>) -> Html {
        let on_change_user = ctx.link().callback(|e: InputEvent| {
            let input = e.target_unchecked_into::<web_sys::HtmlInputElement>();
            Msg::InputUsername(input.value())
        });
        let on_change_pass = ctx.link().callback(|e: InputEvent| {
            let input = e.target_unchecked_into::<web_sys::HtmlInputElement>();
            Msg::InputPassword(input.value())
        });
        let on_submit = ctx.link().callback(|_| Msg::Submit);

        html! {
            <form onsubmit={on_submit}>
                <input type="text" placeholder="Логин"
                    value={self.username.clone()}
                    oninput={on_change_user} />
                <input type="password" placeholder="Пароль"
                    value={self.password.clone()}
                    oninput={on_change_pass} />
                <button type="submit">{ "Войти" }</button>
                { if let Some(err) = &self.error {
                    html!{ <p class="error">{ err }</p> }
                } }
            </form>
        }
    }

    fn update(&mut self, ctx: &Context<Self>, msg: Self::Message) -> bool {
        match msg {
            Msg::InputUsername(u) => { self.username = u; false }
            Msg::InputPassword(p) => { self.password = p; false }
            Msg::Submit => {
                let username = self.username.clone();
                let password = self.password.clone();
                let fut = async move {
                    let resp = Request::post("/api/auth/login")
                        .header("Content-Type", "application/json")
                        .body(format!(r#"{{"username":"{}","password":"{}"}}"#, username, password))
                        .send()
                        .await?;
                    resp.json::<String>().await
                };
                ctx.link().send_future(fut);
                false
            }
            Msg::Response(Ok(jwt)) => {
                LocalStorage::set("jwt", &jwt).ok();
                ctx.props().on_logged_in.emit(());
                true
            }
            Msg::Response(Err(e)) => {
                self.error = Some(e.to_string());
                true
            }
        }
    }
}
