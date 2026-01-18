pub mod ticket {
    use sqlx::{Pool, Postgres, FromRow};
    use serde::{Serialize, Deserialize};
    use uuid::Uuid;

    // definition of "ticket" and CRUD operations for this type
    #[derive(Clone, FromRow, Deserialize, Serialize)]
    pub struct Ticket {
        pub id: Uuid,
        pub year: i32,
        pub month: i32,
        pub transport: String,
        pub count: i32,
        pub cost: f32,
    }

    #[derive(Deserialize)]
    pub struct NewTicket {
        year: i32,
        month: i32,
        transport: String,
        count: i32,
        cost: f32,
    }

    impl Ticket {
        pub async fn create(
            conn: &Pool<Postgres>,
            ticket: NewTicket
        ) {
            sqlx::query!(
                "
            INSERT INTO tickets(year, month, transport, count, cost) VALUES( $1, $2, $3, $4, $5 )
                ",
                ticket.year, ticket.month, ticket.transport, ticket.count, ticket.cost
            )
                .execute(conn)
                .await
                .expect("Error inserting ticket into database");
        }

        pub async fn all_tickets(conn: &Pool<Postgres>) -> Vec<Self> {
            sqlx::query_as(
                "
            SELECT * FROM tickets
                "
            )
                .fetch_all(conn)
                .await
                .expect("Error loading data")
        }

        pub async fn get_by_id(conn: &Pool<Postgres>, id: Uuid) -> Option<Ticket>{
            let tickets = Self::all_tickets(conn).await;
            for ticket in tickets{
                if ticket.id == id{
                    return Some(ticket);
                }
            }
            None
        }

        pub async fn update(
            conn: &Pool<Postgres>,
            ticket: Ticket
        ) {
            sqlx::query!(
                "
            UPDATE tickets set year = $1, month = $2, transport = $3, count = $4, cost = $5
            WHERE id = $6
                ",
                ticket.year, ticket.month, ticket.transport, ticket.count, ticket.cost, ticket.id
            )
                .execute(conn)
                .await
                .expect("Error updating ticket");
        }

        pub async fn delete(conn: &Pool<Postgres>, id: Uuid) {
            sqlx::query!(
                "
            Delete FROM tickets WHERE id = $1
                ",
                id
            )
                .execute(conn)
                .await
                .expect("Error deleting ticket");
        }
    }
}