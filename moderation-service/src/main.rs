use moderation::{service::{Operator, ServiceConfig}, contracts as moderation_protocol};
#[path = "../../src/moderation_contracts.rs"]
mod moderation_contracts;
use moderation_contracts::OrangeModerationScope;

#[tokio::main]
async fn main() {
    let config = ServiceConfig {
        app_name: "Orange".into(),
        recipient: "ella@orange.me".into(),
        env_prefix: "ORANGE".into(),
        default_directory: "state".into(),
        binary_name: "orange-moderation".into(),
        message_id_domain: "orange.me".into(),
        server: air::Name::orange_me(),
    };
    if let Err(error) = Operator::<OrangeModerationScope>::run(config).await {
        eprintln!("{error}");
        std::process::exit(1);
    }
}
