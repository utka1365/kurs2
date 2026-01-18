pub mod user {
    use sqlx::{ Pool, Postgres, FromRow };
    use serde::{Serialize, Deserialize};
    use uuid::Uuid;
    use argon2::{Argon2};
    use password_hash::{ SaltString, PasswordHasher };
    use rand_core::OsRng;

    // definition of user
    #[derive(FromRow, Serialize, Deserialize, Clone)]
    pub struct User {
        pub id: Uuid,
        pub login: String,
        pub password: String,
        pub role: bool
    }

    #[derive(Deserialize, Serialize)]
    pub struct NewUser {
        pub login: String,
        pub password: String,
        pub confirmation: String,
    }

    #[derive(Deserialize, Serialize)]
    pub struct LoginUser{
        pub login: String,
        pub password: String
    }


    #[derive(Deserialize, Serialize)]
    pub struct FilteredUser{
        pub login: String,
        pub role: bool
    }

    async fn calc_hash(pass: String) -> Result<String, String> {
        let salt = SaltString::generate(&mut OsRng);
        let hashed_pass = Argon2::default()
            .hash_password(pass.as_bytes(), &salt)
            .map_err(|e| e.to_string())
            .map(|hash| hash.to_string())
            .expect("Error hashing password");
        Ok(hashed_pass)
    }

    impl User {
        pub async fn create(
            conn: &Pool<Postgres>,
            user: NewUser
        ) -> Result<(), String>{
            let hash = calc_hash(user.password)
                .await
                .expect("Error hashing password");
            sqlx::query_as!(
                User,
                "INSERT INTO users(login, password, role) VALUES( $1, $2, $3)",
                user.login, hash, false
            )
                .execute(conn)
                .await
                .map_err(|e| format!("Error creating user: {e}"))
                .expect("Error creating user");
            Ok(())
        }

        pub async fn all_users(conn: &Pool<Postgres>) -> Vec<Self> {
            sqlx::query_as(
                "
                SELECT * FROM users
                    "
            )
                .fetch_all(conn)
                .await
                .expect("Error loading data")
        }

        pub async fn get_by_id(conn: &Pool<Postgres>, id: Uuid) -> Option<User>{
            let users = Self::all_users(conn).await;
            for user in users{
                if user.id == id{
                    return Some(user);
                }
            }
            None
        }

        pub async fn get_by_login(
            conn: &Pool<Postgres>,
            login: &String
        ) -> Option<User>{
            let users: Vec<User> = User::all_users(conn).await;
            for user in users{
                if &user.login == login{
                    return Some(user);
                }
            }
            None
        }

        pub async fn update(
            conn: &Pool<Postgres>,
            id: Uuid,
            login: String,
            password: String,
            role: bool,
        ) {
            let hash = calc_hash(password)
                .await
                .expect("Error hashing password");
            sqlx::query!(
                "
            UPDATE users set login = $1, password = $2, role = $3 WHERE id = $4
                ",
                login, hash, role, id
            )
                .execute(conn)
                .await
                .expect("Error updating user");
        }

        pub async fn make_admin(conn: &Pool<Postgres>, id: Uuid){
            sqlx::query!(
                "
            UPDATE users set role = $1 WHERE id = $2
                ",
                true, id
            )
                .execute(conn)
                .await
                .expect("Error making administrator");
        }

        pub async fn delete(conn: &Pool<Postgres>, id: Uuid) {
            sqlx::query!(
                "
            DELETE FROM users where id = $1
                ", id
            )
                .execute(conn)
                .await
                .expect("Error deleting user");
        }
    }

    pub async fn filter_user(user: &User) -> FilteredUser{
        FilteredUser{
            login: user.login.clone(),
            role: user.role
        }
    }
}