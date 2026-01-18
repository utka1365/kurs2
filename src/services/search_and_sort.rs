pub mod search_and_sort {
    use serde::{Deserialize, Serialize};
    use sqlx::{FromRow, Pool, Postgres};
    use uuid::Uuid;
    use crate::models::ticket::ticket::*;

    #[derive(Deserialize, Serialize, FromRow)]
    pub struct OptionTicket{
        id: Uuid,
        pub year: Option<i32>,
        pub month: Option<i32>,
        pub transport: Option<String>,
        pub count: Option<i32>,
        pub cost: Option<f32>
    }

    #[derive(Deserialize)]
    pub struct OptionTicketForm{
        pub year: String,
        pub month: String,
        pub transport: String,
        pub count: String,
        pub cost: String
    }

    impl OptionTicket{
        pub async fn new(conn: &Pool<Postgres>, id: &Uuid) -> Self {
            sqlx::query_as(
            "
                INSERT INTO options(id, year, month, transport, count, cost)
                Values($1, $2, $3, $4, $5, $6) RETURNING *
            ")
                .bind(id)
                .bind(None::<Option<i32>>)
                .bind(None::<Option<i32>>)
                .bind(None::<Option<String>>)
                .bind(None::<Option<i32>>)
                .bind(None::<Option<f32>>)
                .fetch_one(conn).await.expect("Error creating options")
        }

        pub async fn from_form(id: &Uuid, form: OptionTicketForm) -> Self{
            let year = match form.year.as_str(){
                "" => None,
                _ => Some(form.year.parse::<i32>().unwrap())
            };
            let month = match form.month.as_str(){
                "" => None,
                _ => Some(form.month.parse::<i32>().unwrap())
            };
            let transport = match form.transport.as_str(){
                "" => None,
                _ => Some(form.transport)
            };
            let count = match form.count.as_str(){
                "" => None,
                _ => Some(form.count.parse::<i32>().unwrap())
            };
            let cost = match form.cost.as_str(){
                "" => None,
                _ => Some(form.cost.parse::<f32>().unwrap())
            };

            let ticket = Self{
                id: id.clone(),
                year,
                month,
                transport,
                count,
                cost
            };

            ticket
        }

        pub async fn get_options(conn: &Pool<Postgres>, id: &Uuid) -> Option<Self>{
            sqlx::query_as!(
                Self,
                "SELECT * FROM options WHERE id = $1",
                id
            ).fetch_optional(conn).await.unwrap_or(None)
        }

        pub async fn update_options(&self, conn: &Pool<Postgres>){
            sqlx::query!(
            "UPDATE options SET year = $1, month = $2, transport = $3, count = $4, cost = $5
              WHERE id = $6",
                self.year, self.month, self.transport,
                self.count, self.cost, self.id
            ).execute(conn).await.expect("Error updating options");
        }
    }

    #[derive(Deserialize, Serialize)]
    pub enum SortFlags{
        NotSorted,
        DateUp,
        DateDown,
        TransportUp,
        TransportDown,
        CountUp,
        CountDown,
        CostUp,
        CostDown
    }

    #[derive(Deserialize)]
    pub struct SortForm{
        pub num: u8
    }

    pub async fn get_flag(num: u8) -> SortFlags{
        match num{
            1 => SortFlags::DateUp,
            2 => SortFlags::DateDown,
            3 => SortFlags::TransportUp,
            4 => SortFlags::TransportDown,
            5 => SortFlags::CountUp,
            6 => SortFlags::CountDown,
            7 => SortFlags::CostUp,
            8 => SortFlags::CostDown,
            _ => SortFlags::NotSorted,
        }
    }

    pub async fn search_tickets(
        conn: &Pool<Postgres>,
        condition: OptionTicket
    ) -> Vec<Ticket> {
        let tickets: Vec<Ticket> = Ticket::all_tickets(conn).await;
        let mut filtered_tickets: Vec<Ticket> = Vec::new();

        for ticket in tickets{
            if condition.year.is_some() &&
                condition.year.unwrap() != ticket.year{
                continue;
            }
            if condition.month.is_some() &&
                condition.month.unwrap() != ticket.month{
                continue;
            }
            if condition.transport.is_some() &&
                condition.transport.as_ref().unwrap() != &ticket.transport{
                continue;
            }
            if condition.count.is_some() &&
                condition.count.unwrap() != ticket.count{
                continue;
            }
            if condition.cost.is_some() &&
                condition.cost.unwrap() != ticket.cost{
                continue;
            }

            filtered_tickets.push(ticket);
        }
        filtered_tickets
    }

    pub async fn sort_tickets(
        tickets: &mut Vec<Ticket>,
        flag: SortFlags
    ){
        match flag{
            SortFlags::DateUp => tickets[..]
                .sort_by(|a, b| a.year.cmp(&b.year).then(a.month.cmp(&b.month))),
            SortFlags::DateDown => tickets[..]
                .sort_by(|a, b| b.year.cmp(&a.year).then(b.month.cmp(&a.month))),
            SortFlags::TransportUp => tickets[..]
                .sort_by(|a, b| a.transport.cmp(&b.transport)),
            SortFlags::TransportDown => tickets[..]
                .sort_by(|a, b| b.transport.cmp(&a.transport)),
            SortFlags::CountUp => tickets[..]
                .sort_by(|a, b| a.count.cmp(&b.count)),
            SortFlags::CountDown => tickets[..]
                .sort_by(|a, b| b.count.cmp(&a.count)),
            SortFlags::CostUp => tickets[..]
                .sort_by(|a, b| a.cost.partial_cmp(&b.cost).unwrap()),
            SortFlags::CostDown => tickets[..]
                .sort_by(|a, b| b.cost.partial_cmp(&a.cost).unwrap()),
            _ => tickets[..].sort_by(|a, b| a.year.cmp(&a.year))
        }
    }
}