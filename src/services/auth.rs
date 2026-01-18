pub mod auth{
    use std::time::{SystemTime, UNIX_EPOCH};
    use axum_extra::extract::{ CookieJar};
    use axum_extra::extract::cookie::{Cookie, SameSite};
    use redis::{
        Client,
        Commands
    };
    use sqlx::{Pool, Postgres};
    use time::Duration;
    use uuid::Uuid;
    use crate::models::user::user::*;

    pub async fn take_user_from_cookie(
        jar: &CookieJar,
        redis: &Client,
        conn: &Pool<Postgres>
    ) -> Option<User>{
        match jar.get("token_id"){
            Some(token) => {
                let expires_at: String = redis
                    .get_connection()
                    .expect("Error connecting to redis")
                    .get(token.value())
                    .expect("");

                if expires_at.parse::<u64>().expect("Error reading token") <
                    SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_secs(){
                    return None;
                }

                let id = match jar.get("user_id"){
                    Some(user) => Uuid::parse_str(user.value())
                        .expect("Error reading uuid"),
                    None => { return None; }
                };
                
                User::get_by_id(conn, id).await
            },
            None => None
        }
    }

    pub async fn create_session(
        jar: CookieJar,
        redis: &Client,
        id: Uuid
    ) -> Result<CookieJar, String>{
        let expires_at = format!(
            "{}", SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_secs() + 86400
        );
        let token_id = Uuid::new_v4().to_string();
        let _: () = redis
            .get_connection()
            .expect("Error connecting to redis")
            .set(token_id.as_str(), expires_at.as_str())
            .map_err(|e| e.to_string())?;

        let jar = jar
            .add(
                Cookie::build(("token_id", token_id))
                    .http_only(true)
                    .same_site(SameSite::Strict)
                    .max_age(Duration::hours(24))
            )
            .add(
                Cookie::build(("user_id", format!("{id}")))
                    .http_only(true)
                    .same_site(SameSite::Strict)
                    .max_age(Duration::hours(24))
            );

        Ok(jar)
    }
}