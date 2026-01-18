pub mod controller{
    use std::sync::Arc;
    use argon2::Argon2;
    use axum::{
        body::Body,
        response::{Html, Redirect, IntoResponse},
        extract::{Form, Path, State},
        http::{Response}
    };
    use axum_extra::extract::CookieJar;
    use redis::Commands;
    use password_hash::{PasswordHash, PasswordVerifier};
    use tera::{Context, Tera};
    use uuid::Uuid;
    use crate::{
        frontend::services::{
            analysis::analysis::*,
            auth::auth::*,
            search_and_sort::search_and_sort::*
        },
        models::{
            ticket::ticket::*,
            user::user::*,
        },
        AppState
    };

    pub enum HndlResponse{
        Page(Html<String>),
        Redir(Redirect)
    }

    impl IntoResponse for HndlResponse{
        fn into_response(self) -> Response<Body>{
            match self{
                HndlResponse::Page(html) => html.into_response(),
                HndlResponse::Redir(redirect) => redirect.into_response()
            }
        }
    }

    pub async fn home(
        State(state): State<Arc<AppState>>,
        jar: CookieJar
    ) -> HndlResponse {
        let user  = match take_user_from_cookie(&jar, &state.redis, &state.conn).await{
            Some(user) => user,
            None => { return  HndlResponse::Redir(Redirect::to("/signin")); }
        };

        let tera = Tera::new("src/frontend/html/*.html").unwrap();

        let mut context = Context::new();
        context.insert("user", &user);

        let body = tera.render("home.html", &context)
            .unwrap_or_else(|_| "500: На сервере произошла ошибка".to_string());
        HndlResponse::Page(Html(body))
    }

    pub async fn sign_in_get() -> Html<String>{
        let tera = Tera::new("src/frontend/html/*.html").unwrap();
        let context = Context::new();
        let body = tera.render("signin.html", &context)
            .unwrap_or_else(|_| "500: На сервере произошла ошибка".to_string());
        Html(body)
    }

    pub async fn sign_in_post(
        State(state): State<Arc<AppState>>,
        jar: CookieJar,
        Form(user): Form<LoginUser>
    ) -> (CookieJar, Redirect){
        let user_from_db = User::get_by_login(&state.conn, &user.login).await;
        if user_from_db.is_none() { return (jar, Redirect::to("/signin")); }
        let User{id, login: _, password: hash, role: _} = user_from_db.unwrap();

        let redirect: Redirect;
        let new_jar: CookieJar;

        let parsed_hash = PasswordHash::new(&hash)
            .expect("Error hashing password");

        if Argon2::default()
            .verify_password(&user.password.as_bytes(), &parsed_hash)
            .is_ok(){

            new_jar = create_session(jar, &state.redis, id)
                .await
                .expect("Error creating session");
            redirect = Redirect::to("/");
        }
        else{
            new_jar = jar;
            redirect = Redirect::to("/signin");
        }

        (new_jar, redirect)
    }
    
    pub async fn sign_up_get() -> Html<String> {
        let tera = Tera::new("src/frontend/html/*.html").unwrap();
        let context = Context::new();
        let body = tera.render("signup.html", &context)
            .unwrap_or_else(|_| "500: На сервере произошла ошибка".to_string());
        Html(body)
    }

    pub async fn sign_up_post(
        State(state): State<Arc<AppState>>,
        jar: CookieJar,
        Form(user): Form<NewUser>
    ) -> (CookieJar, Redirect){
        if User::get_by_login(&state.conn, &user.login).await.is_some(){
            return (jar, Redirect::to("/signup"));
        }

        if user.password != user.confirmation{
            return (jar, Redirect::to("/signup"));
        }

        let login = user.login.clone();
        User::create(&state.conn, user).await.expect("Error creating user");
        let id = User::get_by_login(&state.conn, &login).await.unwrap().id;

        let jar = create_session(jar, &state.redis, id)
            .await
            .expect("Error creating session");

        (jar, Redirect::to("/"))
    }

    pub async fn tickets(
        State(state): State<Arc<AppState>>,
        jar: CookieJar
    ) -> HndlResponse{
        let user  = match take_user_from_cookie(&jar, &state.redis, &state.conn).await{
            Some(user) => user,
            None => { return  HndlResponse::Redir(Redirect::to("/signin")); }
        };

        let options= match OptionTicket::get_options(&state.conn, &user.id)
            .await{
            Some(options) => options,
            None => OptionTicket::new(&state.conn, &user.id).await
        };
        let flag = state
            .redis
            .get_connection()
            .expect("Error sorting")
            .get(&user.id.to_string())
            .unwrap_or(0);

        let mut tickets: Vec<Ticket> = search_tickets(&state.conn, options).await;
        sort_tickets(&mut tickets, get_flag(flag).await).await;

        let tera = Tera::new("src/frontend/html/*.html").unwrap();

        let mut context = Context::new();
        context.insert("user", &user);
        context.insert("tickets", &tickets);

        let body = tera.render("tickets.html", &context)
            .unwrap_or_else(|_| "500: На сервере произошла ошибка".to_string());
        HndlResponse::Page(Html(body))
    }

    pub async fn search(
        State(state): State<Arc<AppState>>,
        jar: CookieJar,
        Form(options): Form<OptionTicketForm>
    ) -> impl IntoResponse{
        let user = take_user_from_cookie(&jar, &state.redis, &state.conn).await;
        let user = user.unwrap().id;

        let options = OptionTicket::from_form(&user, options).await;
        options.update_options(&state.conn).await;

        Redirect::to("/tickets")
    }

    pub async fn change_flag(
        State(state): State<Arc<AppState>>,
        jar: CookieJar,
        Form(sort): Form<SortForm>
    ) -> impl IntoResponse{
        let user = take_user_from_cookie(&jar, &state.redis, &state.conn).await;
        let user = user.unwrap().id;
        let _: () = state
            .redis
            .get_connection()
            .expect("Error setting sort flag")
            .set(user.to_string(), sort.num.to_string())
            .map_err(|e| e.to_string())
            .expect("Error setting sort flag");

        Redirect::to("/tickets")
    }

    pub async fn add_ticket_get(
        State(state): State<Arc<AppState>>,
        jar: CookieJar
    ) -> HndlResponse{
        let user  = match take_user_from_cookie(&jar, &state.redis, &state.conn).await{
            Some(user) => user,
            None => { return  HndlResponse::Redir(Redirect::to("/signin")); }
        };

        if !user.role{
            return HndlResponse::Redir(Redirect::to("/tickets"));
        }

        let tera = Tera::new("src/frontend/html/*.html").unwrap();

        let mut context = Context::new();
        context.insert("user", &user);

        let body = tera.render("addticket.html", &context)
            .unwrap_or_else(|_| "500: На сервере произошла ошибка".to_string());
        HndlResponse::Page(Html(body))
    }

    pub async fn add_ticket_post(
        State(state): State<Arc<AppState>>,
        Form(ticket): Form<NewTicket>
    ) -> impl IntoResponse{
        Ticket::create(&state.conn, ticket).await;
        Redirect::to("/tickets")
    }

    pub async fn update_ticket_get(
        State(state): State<Arc<AppState>>,
        Path(id): Path<Uuid>,
        jar: CookieJar
    ) -> HndlResponse{
        let user  = match take_user_from_cookie(&jar, &state.redis, &state.conn).await{
            Some(user) => user,
            None => { return  HndlResponse::Redir(Redirect::to("/signin")); }
        };

        if !user.role{
            return HndlResponse::Redir(Redirect::to("/tickets"));
        }

        let ticket = Ticket::get_by_id(&state.conn, id).await.unwrap();
        let tera = Tera::new("src/frontend/html/*.html").unwrap();

        let mut context = Context::new();
        context.insert("ticket", &ticket);
        context.insert("user", &user);

        let body = tera.render("updateticket.html", &context)
            .unwrap_or_else(|_| "500: на сервере произошла ошибка".to_string());
        HndlResponse::Page(Html(body))
    }

    pub async fn update_ticket_post(
        State(state): State<Arc<AppState>>,
        Form(ticket): Form<Ticket>
    ) -> impl IntoResponse{
        Ticket::update(&state.conn, ticket).await;
        Redirect::to("/tickets")
    }

    pub async fn delete_ticket(
        State(state): State<Arc<AppState>>,
        Path(id): Path<Uuid>
    ) -> impl IntoResponse{
        Ticket::delete(&state.conn, id).await;
        Redirect::to("/tickets")
    }

    pub async fn users(
        State(state): State<Arc<AppState>>,
        jar: CookieJar
    ) -> impl IntoResponse{
        let users: Vec<User> = User::all_users(&state.conn).await;

        let user  = match take_user_from_cookie(&jar, &state.redis, &state.conn).await{
            Some(user) => user,
            None => { return  HndlResponse::Redir(Redirect::to("/signin")); }
        };

        if !user.role{
            return HndlResponse::Redir(Redirect::to("/"));
        }

        let tera = Tera::new("src/frontend/html/*.html").unwrap();

        let mut context = Context::new();
        context.insert("user", &user);
        context.insert("users", &users);

        let body = tera.render("users.html", &context)
            .unwrap_or_else(|_| "500: на сервере произошла ошибка".to_string());
        HndlResponse::Page(Html(body))
    }

    pub async fn add_user_get(
        State(state): State<Arc<AppState>>,
        jar: CookieJar
    ) -> HndlResponse{
        let user  = match take_user_from_cookie(&jar, &state.redis, &state.conn).await{
            Some(user) => user,
            None => { return  HndlResponse::Redir(Redirect::to("/signin")); }
        };

        if !user.role{
            return HndlResponse::Redir(Redirect::to("/"));
        }

        let tera = Tera::new("src/frontend/html/*.html").unwrap();

        let mut context = Context::new();
        context.insert("user", &user);

        let body = tera.render("adduser.html", &context)
            .unwrap_or_else(|_| "500: На сервере произошла ошибка".to_string());
        HndlResponse::Page(Html(body))
    }

    pub async fn add_user_post(
        State(state): State<Arc<AppState>>,
        Form(user): Form<NewUser>
    ) -> impl IntoResponse{
        if user.password != user.confirmation{
            return Redirect::to("/adduser");
        }
        else{
            User::create(&state.conn, user).await.expect("Error creating user")
        }
        Redirect::to("/users")
    }

    pub async fn change_user_role(
        State(state): State<Arc<AppState>>,
        Path(id): Path<Uuid>
    ) -> impl IntoResponse{
        User::make_admin(&state.conn, id).await;
        Redirect::to("/users")
    }

    pub async fn delete_user(
        State(state): State<Arc<AppState>>,
        Path(id): Path<Uuid>
    ) -> impl IntoResponse{
        User::delete(&state.conn, id).await;
        Redirect::to("/users")
    }

    pub async fn choose_month_get(
        State(state): State<Arc<AppState>>,
        jar: CookieJar
    ) -> impl IntoResponse{
        let user  = match take_user_from_cookie(&jar, &state.redis, &state.conn).await{
            Some(user) => user,
            None => { return  HndlResponse::Redir(Redirect::to("/signin")); }
        };

        let tera = Tera::new("src/frontend/html/*.html").unwrap();

        let mut context = Context::new();
        context.insert("user", &user);

        let body = tera.render("choose_month.html", &context)
            .unwrap_or_else(|_| "500: На сервере произошла ошибка".to_string());
        HndlResponse::Page(Html(body))
    }

    pub async fn choose_month_post(Form(date): Form<Date>) -> impl IntoResponse{
        let path = format!("/analysis/{}/{}", date.year, date.month);
        Redirect::to(&path)
    }

    pub async fn analysis(
        State(state): State<Arc<AppState>>,
        Path((year, month)): Path<(i32, i32)>,
        jar: CookieJar,
    ) -> impl IntoResponse{
        let user  = match take_user_from_cookie(&jar, &state.redis, &state.conn).await{
            Some(user) => user,
            None => { return  HndlResponse::Redir(Redirect::to("/signin")); }
        };

        let tickets = Ticket::all_tickets(&state.conn).await;
        let (profit, transports) =
            individual_task(tickets, month, year);

        let tera = Tera::new("src/frontend/html/*.html").unwrap();

        let mut context = Context::new();
        context.insert("user", &user);
        context.insert("profit", &profit);
        context.insert("transports", &transports);

        let body = tera.render("analysis.html", &context)
            .unwrap_or_else(|_| "500: На сервере произошла ошибка".to_string());
        HndlResponse::Page(Html(body))
    }
}