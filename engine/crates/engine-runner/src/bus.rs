use redis::{streams::StreamReadReply};
use std::error::Error;

pub struct Incomming {
    pub id: String,
    pub req: String,
    pub ts: u64,
    pub payload: String,
}

pub struct Bus {
    conn: redis::Connection,
    last_id: String,
}

impl Bus {
    pub fn connect(_url: &str) -> Result<Bus, Box<dyn Error>> {
        let client = redis::Client::open(_url)?;
        let mut conn = client.get_connection()?;

        let pong: String = redis::cmd("PING").query(&mut conn)?;
        println!("Connected to redis: {}", pong);
        Ok(Bus {
            conn,
            last_id: String::from("0"),
        })
    }

    pub fn next_command(&mut self) -> Result<Incomming, Box<dyn Error>> {
        loop {
            let reply: Option<StreamReadReply> = redis::cmd("XREAD")
                .arg("COUNT")
                .arg(1)
                .arg("BLOCK")
                .arg(0)
                .arg("STREAMS")
                .arg("commands")
                .arg(&self.last_id)
                .query(&mut self.conn)?;

            let Some(reply) = reply else {
                continue;
            };
            let Some(key) = reply.keys.into_iter().next() else {
                continue;
            };
            let Some(entry) = key.ids.into_iter().next() else {
                continue;
            };

            self.last_id = entry.id.clone();

            let req: String = entry.get("req").ok_or("entry has no req field")?;
            let ts: u64 = entry.get("ts").ok_or("entry has no ts field")?;
            let payload: String = entry.get("cmd").ok_or("entry has no command field")?;

            return Ok(Incomming {
                id: entry.id,
                req,
                ts,
                payload,
            });
        }
        // todo!()
    }

    pub fn publish_events(
        &mut self,
        req: &str,
        ts: u64,
        cmd_id: &str,
        first_seq: u64,
        last_seq: u64,
        evs_json: &str,
    ) -> Result<(), Box<dyn Error>> {
        // id of newly created entry.
        let _new_id: String = redis::cmd("XADD")
            .arg("events")
            .arg("*")
            .arg("req")
            .arg(req)
            .arg("ts")
            .arg(ts)
            .arg("cmd_id")
            .arg(cmd_id)
            .arg("first_seq")
            .arg(first_seq)
            .arg("last_seq")
            .arg(last_seq)
            .arg("evs_json")
            .arg(evs_json)
            .query(&mut self.conn)?;

        Ok(())
    }
}
