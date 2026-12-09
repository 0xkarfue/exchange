use engine_core::{command::Command, event::SequencedEvent};

pub fn decode_command(_text: &str) -> Result<Command, serde_json::Error> {
    let command: Result<Command, serde_json::Error> = serde_json::from_str(_text);
    command
}

pub fn encode_event(_event: &SequencedEvent) -> Result<String, serde_json::Error> {
    let event_text: Result<String, serde_json::Error> = serde_json::to_string(_event);
    event_text
}