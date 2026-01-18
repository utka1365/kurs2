pub mod analysis{
    use std::collections::HashMap;
    use serde::{Deserialize, Serialize};
    use crate::models::ticket::ticket::*;

    #[derive(Serialize)]
    pub struct Transport{
        name: String,
        cnt: i32
    }

    #[derive(Deserialize)]
    pub struct Date{
        pub year: i32,
        pub month: i32
    }

    pub fn individual_task(
        tickets: Vec<Ticket>,
        month: i32,
        year: i32
    ) -> (f32, Vec<Transport>) {
        let mut profit: f32 = 0.0;
        let mut map: HashMap<String, i32> = HashMap::new();
        for ticket in tickets {
            if ticket.month == month && ticket.year == year {
                profit += ticket.count as f32 * ticket.cost;
                map
                    .entry(ticket.transport.to_string())
                    .and_modify(|cnt| *cnt += ticket.count)
                    .or_insert(ticket.count);
            }
        }

        let mut transports: Vec<Transport> = Vec::new();
        for (name, count) in &map{
            transports.push(
                Transport{
                    name: name.clone(),
                    cnt: *count
                }
            );
        }

        transports[..].sort_by(|a, b| b.cnt.cmp(&a.cnt));

        (profit, transports)
    }
}