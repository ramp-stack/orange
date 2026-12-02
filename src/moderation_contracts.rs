use air::Id;
use crate::moderation_protocol::ModerationScope;

/// These identifiers retain compatibility with Orange's deployed moderation service.
#[derive(Clone, Debug, Hash)]
pub struct OrangeModerationScope;

impl ModerationScope for OrangeModerationScope {
    fn bans_id() -> Id {Id::hash("Orange.Moderation.Bans.v1")}
    fn reports_id() -> Id {Id::hash("Orange.Moderation.Reports.v2")}
    fn discovery_token() -> Id {Id::hash("Orange.Moderation.Discovery.v1")}
    fn unauthorized_ban_message() -> String {"Only Orange's moderator can change bans.".into()}
}

