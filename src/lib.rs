use chk::{App, Assets, RootInfo, ChkTheme, Context,
    Color, Theme, Invitations};
use ramp::prism::air::Name;

use chk::moderation::contracts as moderation_protocol;
mod moderation_contracts;

ramp::run!(chk::Application<Orange>);

#[derive(Clone, Debug)]
pub struct Orange {
    invitations: Invitations<Name>,
}

impl App for Orange {
    type DesignSystem = chk::PelicanUi;
    type Invitation = Name;

    fn name() -> String {"Orange".into()}

    fn new(_ctx: &mut Context) -> Self {
        Self {invitations: Invitations::new(
            |name| format!("https://orange.me/invite.html?name={name}"),
            |input| {
                let name = ["https://orange.me/invite.html?name=", "https://www.orange.me/invite.html?name=",
                    "orange-contact://contact/"].iter().find_map(|prefix| input.strip_prefix(prefix))?;
                if name.len() != 66 || !name.bytes().all(|c| c.is_ascii_hexdigit()) {return None;}
                let parsed: Name = name.parse().ok()?;
                (parsed.to_string() == name).then_some(parsed)
            },
            |ctx, name| {
                chk::profiles::Profile::from_name(ctx, name);
                chk::Action::message(&chk::ContactInvitations::default(), name)
            },
        )}
    }

    fn assets(&self) -> Assets {
        Assets::new(vec![include_dir::include_dir!("$CARGO_MANIFEST_DIR/resources")])
    }

    fn terms(&self) -> Option<Vec<(String, String)>> {
        Some(vec![
            (
                "Welcome to Orange!".into(),
                "These Terms of Use (“Terms”) govern your access to and use of Orange. If you do not agree to these Terms, do not access or use Orange.".into(),
            ),
            (
                "1. The Orange Service".into(),
                "Orange provides peer-to-peer messaging so you can connect with others through your AirName, communicate privately, participate in group conversations, and share messages and media.".into(),
            ),
            (
                "2. Your Commitments".into(),
                "Providing a safe service requires that everyone do their part. Orange has zero tolerance for objectionable content or abusive users. You cannot use Orange to share illegal, pornographic, sexually explicit, exploitative, hateful, or threatening content, or content that encourages violence. Sexual abuse or exploitation of children is strictly prohibited.\n\nYou cannot bully, harass, stalk, impersonate, scam, or spam others. You cannot evade someone’s block or continue contacting someone who has asked you to stop. You cannot use Orange for unlawful, misleading, or fraudulent purposes, interfere with its operation, or access another person’s account or information without authorization.".into(),
            ),
            (
                "3. Respect Other People’s Rights".into(),
                "You cannot share someone else’s private or confidential information, or intimate images, without permission. You must have the necessary rights to the messages and media you share, whether through ownership, permission, or applicable law.".into(),
            ),
            (
                "4. Your Content".into(),
                "We do not claim ownership of your content. You remain responsible for the content you send and share through Orange. These rules apply to direct messages and group conversations, including text, photos, videos, GIFs, and stickers.".into(),
            ),
            (
                "5. Moderation and Account Removal".into(),
                "Orange moderates its service and may disable or remove accounts that violate these Terms, engage in abusive behavior, or share objectionable content. We may also restrict access where permitted or required by law or where necessary to protect other users and the service.".into(),
            ),
            (
                "6. Your Agreement".into(),
                "For App Store versions of Orange, Apple’s Standard EULA applies alongside these rules. By selecting Agree and continue, you agree to these Terms and the applicable EULA.\nhttps://www.apple.com/legal/internet-services/itunes/dev/stdeula/".into(),
            ),
        ])
    }

    fn messaging(&self, ctx: &mut Context) -> Option<std::rc::Rc<dyn chk::MessagingPolicy>> {
        let authority = option_env!("ORANGE_MODERATOR_AIRNAME").and_then(|name| name.parse().ok());
        let filter = chk::moderation::filtering::LocalFilter::new(&ctx.hardware, "orange.media-review.v1");
        Some(std::rc::Rc::new(chk::Moderation::<moderation_contracts::OrangeModerationScope>::new(
            ctx, chk::ModerationConfig::new(Self::name(), authority),
        ).with_filter(filter)))
    }

    fn invitations(&self, _ctx: &mut Context) -> Option<Invitations<Name>> {
        Some(self.invitations.clone())
    }

    fn roots(&self, ctx: &mut Context, theme: &Theme,
        invitations: Option<&Invitations<Name>>) -> Vec<RootInfo> {
        let invitations = invitations.expect("Orange configures contact invitations");
        vec![
            RootInfo::messages(ctx, theme, invitations),
            RootInfo::contacts(ctx, theme, invitations),
            RootInfo::profile(ctx, theme, invitations),
        ]
    }

    fn theme(&self) -> ChkTheme {ChkTheme::Dark(Color::from_hex("#eb343a", 255))}
}
