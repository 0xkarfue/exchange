use engine_core::engine::Engine;

mod bus;
mod codec;
mod config;

fn main() {
    let (markets, assets) = config::load();
    let mut engine = Engine::new(markets, assets);
    let mut bus = bus::Bus::connect("redis://127.0.0.1:6379").expect("could not connect to redis");

    loop {
        let incoming = match bus.next_command() {
            Ok(message) => message,
            Err(err) => {
                eprintln!("could not read from redis: {err}");
                continue;
            }
        };
        let command = match codec::decode_command(&incoming.payload) {
            Ok(command) => command,
            Err(err) => {
                eprintln!("bad command in request {}: {err}", incoming.req);
                continue;
            }
        };

        let events = engine.apply(command);

        if events.is_empty() {
            continue;
        }

        let first_seq = events.first().unwrap().seq.0;
        let last_seq = events.last().unwrap().seq.0;

        let encoded_events: Result<Vec<String>, _> =
            events.iter().map(codec::encode_event).collect();

        let encoded_events = match encoded_events {
            Ok(encoded) => encoded,
            Err(err) => {
                eprintln!("could not encode events: {err}");
                continue;
            }
        };

        let evs_json = format!("[{}]", encoded_events.join(","));

        if let Err(err) = bus.publish_events(
            &incoming.req,
            incoming.ts,
            &incoming.id,
            first_seq,
            last_seq,
            &evs_json,
        ) {
            eprintln!("could not write events to redis: {err}");
        }
    }
}
