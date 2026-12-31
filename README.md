# Orange

## GIF configuration

CHK reads `option_env!("GIPHY_API_KEY")` when CHK itself is compiled. Export the
variable before building, or create `.cargo/config.toml` inside Orange:

```toml
[env]
GIPHY_API_KEY = "your_key_here"
```

This local configuration is ignored by Git and supplies the key to dependency
builds as well as Orange. An exported `GIPHY_API_KEY` overrides the file value.
Run Cargo from the Orange directory so it discovers this configuration. Rebuild
after changing the key; the mobile app does not need the file at runtime.
The previous `.env` file is no longer read automatically.

## Frontend setup

Orange depends on the sibling `pelican-chk` bridge and imports CHK through its
`pelican_chk::chk` re-export. The bridge depends on local CHK and Pelican UI
checkouts. `Orange` implements `chk::App`, and `pelican_chk::run!(Orange)`
handles the native entry point, resource embedding, and theme, so Orange does not import or
return `Drawable`. The initial
account is public; no visibility argument is required. CHK has no `pelican_ui` feature.
Backend dependencies use published Ramp 3.0.4, Maverick 5.0.2, and AIR Notifications 0.2.3.
This includes native text autocorrection and notification registration recovery. The older
Ramp 3.0.0 copy in `vendor/ramp2` is not used by this dependency graph.

```sh
git clone git@github.com:ramp-stack/orange.git
cd orange
cargo check --locked
cargo install cargo-piston --version 0.5.8 --locked --force
```

Keep the committed `Cargo.lock`; no `cargo update` is needed. Keep `pelican-chk`, `chk`, and `pelican_ui` as sibling checkouts. Use local Cargo overrides for related development and
keep those overrides out of release manifests.

The reviewed sibling revisions for the native text, list alignment, wrapped-message
bubble, and moderation fixes are:

| Sibling | Revision |
| --- | --- |
| `ramp` | `547b905d60eddb746a3aa0b3ea6e2745565c0f06` |
| `pelican_ui` | `b8c36213d812ca3acfd498efe2284786b93fb32a` |
| `moderation` | `d8130c46dc5c11552faba166750f101de3a2ed77` |

Use those revisions in the corresponding local sibling checkouts. The updated lockfile
selects tract 0.22.3; confirm the build uses the pinned sibling versions rather than
unreviewed branch heads.

In the local `/Users/ellamae/ramp` workspace, the parent `.cargo/config.toml` patches
CHK, Pelican UI, and PTSD to their sibling checkouts. This preserves local UI edits
while using the published backend fixes. Run Cargo from inside this workspace; local
lockfiles reflect these path overrides.

Restore the complete Cargo Piston identity backup supplied privately by Caleb with
`cargo piston restore "<complete backup line>"`. Then run `cargo piston setup` in
`orange` and select team `RYYG6X8WK7`. Keep the backup out of Git, screenshots, and
build logs. The manifest contains only the team's public identity.

Choose one development platform per command:

```sh
cargo piston dev macos
cargo piston dev ios
cargo piston dev android
cargo piston dev linux
```

For a connected iPhone, unlock it and enable Developer Mode. Piston builds, signs,
installs, and streams logs. It uses the existing `org.ramp.orange` identifier.
Press Ctrl-C to end the development session. Xcode and Apple account sign-in are
required for iOS development; Piston reports missing prerequisites. If several
devices match, select a number from Piston's device list, or enter `q` to cancel.
Use `--device "<device name or UDID>"` to select one explicitly, including in scripts.

For the Pelican component studio, clone `pelican_ui` and run from that checkout:

```sh
cargo run --locked --features demo --bin pelican_ui
```

Send setup or build issues to `caleb@orange.me` with your OS, the command, repository
commit IDs, and relevant error output with secrets removed. Frontend changes can
be pushed directly. Backend changes go through pull requests reviewed by Caleb.

## Application resources

Piston generates the iPhone/iPad bundle from the Cargo configuration. The minimum
supported iOS version is 17.0.

- `icon.png` is the original Orange icon; Piston generates its required sizes.
- `ios/OrangeLaunchScreen.storyboard` and `ios/OrangeLaunchWordmark.png` preserve the black launch
  screen with the centered Orange wordmark.
- `ios/Info.plist` contains Orange's display name, dark appearance, camera/photo
  explanations, orientations, and background declarations.
- `package.metadata.piston.ios` selects the signing team, bundle identifier,
  plist, and launch resources.

The legacy `orange/` Xcode project remains for reference. Cargo Piston uses the
configuration above. Development commands do not upload to TestFlight.

## Profiles and device linking

Orange uses public profiles through CHK, including existing and linked accounts
and the first profile on a new installation. **Profiles → Create** creates a new
public AirName immediately,
without a public/private selector. Profile information is public; conversations
remain private. Other CHK apps can still choose their own profile visibility.

The profile selector shows each profile's shortened AirName beneath its username.
Group avatars use the group icon when no photo is set, including group photo inputs
and groups the current profile has left.

Tapping a sent or received photo or video opens its viewer. Swipe left or right
to browse available photos and videos in the same conversation. Info opens the
current message's details; Back returns to the same photo zoom or paused video
position. Text messages open message details directly.

Deleting a message opens a confirmation page. Cancel returns to message info;
Delete removes the selected message and closes the confirmation, details and any
media viewer to restore the existing conversation, including its draft and scroll
position.
**Profiles → Link** opens the scanner to use an account already on another device.
Contact profiles are read-only; only their owner edits the shared information.
Their header follows the contact's current username. The page refreshes only for
that contact's public profile or block/mute relationship with the active account.
Existing identities use the current public-profile contract. Private-profile data
is not copied into it; any existing public-profile data remains in use.

To use the same account on a computer and phone:

1. On the device with the account, open **My Profile** and select **Link to device**
   beneath the AirName to show the linking QR code.
2. On the receiving device, open **Profiles → Link** and scan the QR code.

The receiving device shows **Linking profile...** while credentials transfer and
the profile and message histories load, including saved terms acceptance. Only then
does it open the linked profile. The source returns to My Profile after the receiver
saves its credentials. Neither device asks for approval, a matching code, or an extra
Continue step. Interrupted imports resume loading when the app reopens.

Showing and scanning the QR code are available through the same flows on all
hardware targets; they are not restricted to desktop or mobile. The code has no
expiry; going Back cancels an unfinished link, and completed codes cannot be reused.

The QR code does not contain the account credentials, but anyone who scans a valid
code can link the profile. A single AIR session locks the first confirmed recipient's
AirName and fresh encryption key. The source encrypts the credentials specifically
for that receiver and sends them in the same session; there is no separate transfer
contract or extra approval step. Both devices must use the new `chk-link-v3:` format.
The receiving device reuses an existing profile with the same AirName instead of
adding a duplicate, saves the profile before acknowledging completion to the source,
and switches to it. Both devices use the
same AirName and load its AIR-backed data; device-local caches and settings are
not automatically transferred.

This transfers the full identity and does not provide per-device revocation.
Push registration for additional identities remains unchanged and deferred.
The linking flow has been source-reviewed but has not yet been runtime-validated
between devices.

## Chat notifications

Orange's messaging root enables notifications for new chat contracts through AIR.
AIR persists each chat's notification setting; startup does not overwrite saved mutes.
Muting and unmuting call the contract's notification switch directly, without a separate
CHK notification service. Profile mute appears only when a direct chat already exists.
Leaving a group or declining a message request disables that chat's notifications;
accepting a request enables them.
Tapping Message on a contact's profile accepts any pending or previously declined
request and opens the existing conversation directly.

This update uses fresh AIR instance caches. Existing server history is loaded again, but unsent
work in the previous instance caches is not recovered. There is no cache migration; the saved
AIR identity is retained.

Build through Cargo Piston after restoring the team's developer identity. Piston retrieves
notification credentials from the encrypted AIR developer contract and configures the selected
Apple platform. iPhone development uses sandbox APNs; TestFlight uses production APNs and
requires its own notification configuration.

On October 29, 2026, real APNs sandbox delivery passed on an iOS 26.3 simulator: an incoming
chat message produced a native notification with Orange stopped; tapping it reopened Orange,
loaded the message, and rearmed its watch. This did not validate production APNs or a physical
iPhone. Piston's simulator flow currently skips remote notification setup; that test built and
bundled Orange directly with the development notification configuration.

## iOS FFmpeg libraries

Ramp 3.0.4 uses published Maverick 5.0.2 and the shared `media2` 0.1.1 crate. Media requires
`ramp-ffmpeg` 9.0.4 or later and `ramp-ffmpeg-sys` 9.0.5 or later. `Cargo.lock` selects those releases
and the 9.0.2 binary packages from crates.io. Cargo selects separate precompiled libraries for ARM64
devices, ARM64 simulators, and Intel simulators. These builds do not compile FFmpeg
or NASM or run Make. The legacy Xcode project selects the matching Rust static
library for each SDK, architecture, and Debug/Release configuration.

Update the Orange checkout and use its committed lockfile on other machines. The dependency
requirements prevent selecting the old sys 9.0.4 source build; no local backend checkout,
FFmpeg fork, or separate FFmpeg update command is required.

## Content checks and moderation

CHK provides the reporting and appeal pages and optional on-device media
filtering. The separate `moderation` crate owns the shared contracts, model
assets, server and reusable deployment tools. Orange configures its app name,
moderation ID, authority, report email, and local cache
namespace in `src/lib.rs`. Export `Orange::moderation()` for the shared moderation executable.
Its terms and service
deployment configuration remain app-specific. Other CHK apps can opt in with
their own scope and moderator without inheriting Orange's terms or bans.

Content classification does not delay or reject sending a message. Text and
attachments enter the normal send path immediately; delivery still depends on
the network and the conversation's permissions. Confirmed messaging bans still
prevent sending. Received-media checks run separately on-device; ordinary
conversation content is not sent to a moderation service. GIFs are downloaded from their existing source for
local checking, including GIFs from GIPHY. Received photos, stickers, GIFs, and videos are also checked
on-device. Still images use a blurred preview while checking. Animations and
videos progressively display frames inside the verified portion of the exact
source being scanned, holding the last verified frame if playback catches up.
There is no “Loading…” label. A flagged frame stops the preview; only positive
sexual-imagery or graphic-violence/gore flags require permission to view. Ordinary screenshots and other
unflagged media display normally. Download or decoding failures are not treated
as evidence of sensitive content. Successful media checks are saved in the
device's local cache and reused across launches and chats for
identical media. Concurrent requests for the same content share one check.
Only a content fingerprint and verdict are stored; images and results are not
uploaded or shared with other group members. Each device performs its own first
check. Changing the models or the explicit detection-policy revision invalidates
saved results; unrelated code and dependency updates do not. Failed checks are
not saved. Viewing choices remain session-only. A video's poster result never
stands in for its full clip, which has a separate content fingerprint.

On iOS and macOS, Orange uses converted Core ML versions of the same classifiers,
through Maverick's generic native-model interface. Core ML may use the CPU, GPU,
or Neural Engine as supported by the model and device. Models prepare on a worker
when CHK's received-media service first initializes Orange's filter; compiled models
are cached between launches. The filter is configured independently of reporting and bans.
Other platforms, or a failed native-model load, use the bundled Tract CPU models.
The model scores and thresholds retain the same meaning across both backends.
All distinct animation frames are checked using the same decoder and timestamps
as playback; identical resized frame inputs reuse their result within the scan.
Progressive previews contain no audio and cannot open unrestricted playback
until checking completes. An interrupted scan holds its last verified frame and
does not save a successful verdict. Cache lookups for visible media run independently
of the scan queue, so an already-checked picture does not wait behind a new GIF.

The local classifiers screen for sexual imagery and graphic violence/gore.
They can miss harmful content or flag harmless
content, and do not reliably detect every violent action, including non-graphic
fights. They do not understand every language or context, classify audio, or read
text within images. See [the model notice](../moderation/moderation/model-NOTICE.txt) for provenance,
licenses, resource limits, and accuracy limitations. A copy of that notice is
embedded in the app's resources.

Reports are explicit private submissions containing the reporter's and subject's
AirNames, the reason the user selects, and reporter-written details. Reporting
from a message identifies its sender without copying message text, media,
attachments, or message metadata into the report. Profile reports and appeals
also contain no conversation content. Orange never gives the moderation service
a conversation channel, membership list, room access, media channel, or URL to
fetch. Normal on-device filtering is unchanged.

`Orange::moderation()` supplies the shared report configuration, registered by the
entry point. Moderation initialization resumes saved reports for every account;
Orange's root builders only describe the tabs and their content.

The [moderation service](../moderation/deploy/orange/OPERATIONS.md) receives reports over AIR
and emails the case to `ella@orange.me` using Amazon SES. Reports from updated
builds contain no message content for the server to classify; the moderator
reviews the reporter's explanation and explicitly queues a ban or unban.
The existing report schema is unchanged, with an empty evidence vector. Older
builds can still submit evidence, and previously stored reports are not changed
or deleted. The service retains its sexual-imagery and abusive-text review for
those reports; classifier flags are review aids, not automatic ban decisions or
proof of authorship. See the service guide for the exact operator commands.

Start and verify that service before setting `ORANGE_MODERATOR_AIRNAME` in the
app's build environment. Use the service's public AirName, never its private key
or SMTP credentials. This value can be exported before Cargo runs or added to
the local `.cargo/config.toml` `[env]` table. Rebuild after changing it.

Without a moderator configured, local filtering still runs, but reporting says
the service is unavailable and no ban list is enforced. With a moderator
configured, the app loads its signed registry in the background and permits sends
unless it has a confirmed ban for the current AirName.
Confirmed bans make conversations read-only. Messages and conversation alerts show
“You have been banned” with a “View details” button to the reason and appeal action.
Other app features stay available. Offline clients retain their last confirmed
decision. Old or modified clients can bypass app-level restrictions; this is not
a transport-level ban.

## TestFlight

```sh
cargo piston deploy testflight
```

This uses the same Orange identifier, team, icon and launch resources as development.
It builds for distribution and waits for Apple's processing result. No App Store
screenshots are needed. Piston prompts for missing App Store Connect credentials, as described in
[Piston's documentation](https://github.com/CalebCouch/cargo-piston). Select Xcode 26 or later
with the iOS 26 SDK or later. The command reports missing prerequisites before building.

Use `cargo piston deploy testflight --prepare-only` to check setup, or add `--setup`
to replace the saved account configuration. Deployment displays progress and stays
running until the build is ready or fails. After an interruption, rerun the same
command to resume an existing upload without building or uploading again. Increase
`package.version` before each new binary upload; both Apple version fields use its
numeric version. Piston keeps waiting during export-compliance steps and opens the
TestFlight page when answers are required. Tester-group setup is separate.
