use pelican_chk::{
    chk::*, moderation::{contracts::ReportKind, ModerationConfig},
};

use std::rc::Rc;

pelican_chk::run!(Orange, |ctx| ctx.set_resource(Orange::moderation()));

pub struct Orange;

impl App for Orange {
    fn name() -> String {"orange".into()}

    fn appearance() -> Appearance {Appearance::Dark(Color::from_hex("#eb343a", 255))}

    fn roots(ctx: &Context) -> Vec<Root> {
        vec![
            Root::general(
                "Messages", "messages",
                messages::ChatRoom::has_unread(ctx),
                Orange::messages_root(ctx),
            ),
            Root::general("Contacts", "group", false, Orange::contacts_root(ctx)),
            Root::identity(
                "Profile",
                ctx.air().me(),
                ctx.accounts.has_other_unread(ctx),
                Orange::profile_root(ctx),
            ),
        ]
    }

    fn terms() -> Option<Vec<(String, String)>> {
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
}

impl Orange {
    pub fn moderation() -> ModerationConfig {
        ModerationConfig {
            id: Id::hash("Orange.Moderation"), app_name: Orange::name(),
            authority: Some(env!("ORANGE_MODERATOR_AIRNAME").parse().unwrap()),
            recipient: "ella@orange.me".into(),
        }
    }

    pub fn messages_root(ctx: &Context) -> Activity {
        let air = ctx.air();
        Activity::view(
            Some(Action::run("New message", |ctx| Ok(Outcome::Open(Orange::new_message(ctx))))),
            None,
            Some(vec![
                air.instances::<messages::ChatRoom>().watch_all(),
                air.instances::<media::Media>().watch_all(),
                air.instances::<profile::PublicProfile>().watch_all(),
                air.instances::<messages::Mute>().watch_all(),
            ]),
            |ctx| (
                "Messages".into(),
                Some(("search".into(), Action::run("Search", |ctx| Ok(Outcome::Open(Orange::search_messages(ctx)))), false)),
                vec![Display::list(
                    messages::ChatRoom::list_recent_messages(ctx, Orange::chat_room),
                    Some("No messages yet.\nGet started by messaging a friend.".into()),
                )],
            ),
        )
    }

    pub fn contacts_root(ctx: &Context) -> Activity {
        let air = ctx.air();
        Activity::view(
            Some(Action::open("New contact", "add_user", Orange::new_contact(ctx, |ctx, name| {
                Outcome::Open(Orange::contact_profile(ctx, name))
            }))),
            None,
            Some(vec![
                air.instances::<profile::PublicProfile>().watch_all(),
                air.instances::<profile::Block>().watch_all(),
            ]),
            |ctx| (
                "Contacts".into(),
                Some(("search".into(), Action::run("Search", |ctx| Ok(Outcome::Open(Orange::search_contacts(ctx)))), false)),
                vec![Display::list(
                    messages::ChatRoom::list_contacts(ctx, Orange::contact_profile),
                    Some("No contacts yet.\nGet started by adding a friend.".into()),
                )],
            ),
        )
    }

    pub fn profile_root(ctx: &Context) -> Activity {
        let air = ctx.air();
        Activity::view_and_edit(
            "My Profile",
            Some(vec![match ctx.accounts.visibility() {
                profile::ProfileVisibility::Public => air.instances::<profile::PublicProfile>()
                    .watch_instances(vec![profile::PublicProfile::own(&air).id()]),
                profile::ProfileVisibility::Private => air.instances::<profile::Profile>()
                    .watch_instances(vec![profile::Profile::open(&air, air.me()).id()]),
            }]),
            |ctx| {
                let profile = profile::Profile::me(ctx);
                let invite_url = OrangeLinks::url(profile.name);
                let airname = profile.name.to_string();
                let utility = Some((
                    "accounts".into(),
                    Action::run("Profiles", |ctx| Ok(Outcome::Open(Orange::profiles_picker(ctx)))),
                    ctx.accounts.has_other_unread(ctx),
                ));
                (utility, vec![
                    Item::Edit(Get::avatar("Avatar", "profile", Some("avatars")), profile.avatar_image().into()),
                    Item::Edit(Get::string("Username", true, Vec::new(), None), profile.username.into()),
                    Item::Edit(Get::string("About me", false, Vec::new(), None), profile.about.into()),
                    Item::Display(Display::data("AirName", airname.clone(), vec![
                        ("copy", Action::copy_text(airname)),
                        ("qr_code", Action::open("Display QR code", "qr_code", Orange::share_qr(profile.name))),
                        ("send", Action::share_text(invite_url)),
                        ("link", Action::run("Link to device", |ctx| Ok(Outcome::Open(Orange::link_to_device(ctx))))),
                    ])),
                ])
            },
            |ctx, values| {
                let me = ctx.air().me();
                profile::Profile::save(ctx, me, values)
            },
        )
    }

    pub fn chat_request(ctx: &Context, room_id: Id) -> Activity {
        let air = ctx.air();
        Activity::view(
            Some(Action::run("Accept", move |ctx| {
                messages::ChatRoom::get(ctx, room_id).respond(ctx, true);
                Ok(Outcome::Open(Orange::chat_room(ctx, room_id)))
            })),
            Some(Action::run("Decline", move |ctx| {
                let room = messages::ChatRoom::get(ctx, room_id);
                room.respond(ctx, false);
                let (sender, visual) = room.request_sender(ctx);
                let kind = if room.is_group() {"group message"} else {"message"};
                Ok(Outcome::confirmation(
                    "Request declined", format!("Declined {kind} request from {sender}."),
                    visual, "cancel", Tone::Danger,
                ))
            })),
            Some(vec![
                air.instances::<messages::ChatRoom>().watch_instances(vec![room_id]),
                air.instances::<profile::PublicProfile>().watch_all(),
            ]),
            move |ctx| {
                let room = messages::ChatRoom::get(ctx, room_id);
                let sender = room.request_sender(ctx).0;
                let text = match &room.group {
                    Some(group) => match group.name.trim() {
                        "" | "Group message" => format!("You received a group request from {sender}"),
                        name => format!("You received a group request to join \"{name}\" from {sender}"),
                    },
                    None => format!("You received a message request from {sender}"),
                };
                ("Message request".into(), None, vec![
                    Display::avatar(
                        room.avatar(ctx), if room.is_group() {"group"} else {"profile"},
                        Some(("envelope", Tone::Brand)),
                    ),
                    Display::text(text),
                ])
            },
        )
    }

    pub fn chat_room(ctx: &Context, room_id: Id) -> Activity {
        let room = messages::ChatRoom::get(ctx, room_id);
        if !room.is_accepted(ctx) {return Orange::chat_request(ctx, room_id);}
        room.mark_read(ctx);
        Activity::view_and_input(
            room.title(ctx),
            move |_| (
                Some(("info".into(), Action::run("Info", move |ctx| {
                    let room = messages::ChatRoom::get(ctx, room_id);
                    Ok(Outcome::Open(if room.is_group() {Orange::chat_info(ctx, room_id)} else {
                        let me = ctx.air().me();
                        Orange::contact_profile(ctx, room.members.iter().copied()
                            .find(|&member| member != me).unwrap_or(me))
                    }))
                }), false)),
                vec![Display::messages(
                    room_id, MessageType::Chat, None, Some("No messages yet.".into()), Some(Rc::new(move |ctx, msg| {
                        let pops = match &msg.body {
                            messages::MessageContent::Media(id) if ctx.air().instances::<media::Media>().list()
                                .get(id).is_some_and(|media| matches!(media.pending().bytes()[0], 1 | 2)) => 3,
                            _ => 2,
                        };
                        Action::open("Message", "info", Orange::message_details(ctx, room_id, msg, pops))
                    })),
                )],
            ),
            "Message",
            vec![Action::PickImage, Action::TakePhoto, Action::PickVideo, Action::PickGif],
            move |ctx, value| room.send_message(ctx, value),
        )
    }

    pub fn message_details(ctx: &Context, room_id: Id, message: messages::Message, pops: usize) -> Activity {
        let message_id = message.id;
        let air = ctx.air();
        let mut instances: Vec<(Box<dyn DynInstances>, Option<InstanceSnapshotFn>)> = vec![
            air.instances::<messages::ChatRoom>().watch_instances(vec![room_id]),
            air.instances::<profile::PublicProfile>().watch(move |profile| profile.name == message.author),
        ];
        if let messages::MessageContent::Media(id) = message.body {
            instances.push((air.instances::<media::Media>().boxed(), Some(Rc::new(move |instance| {
                (instance.id() == id).then(|| Id::hash(&instance.confirmed().is_some()))
            }))));
        }
        Activity::view(None, None, Some(instances), move |ctx| {
            ("Message info".into(), None, vec![
                Display::messages(room_id, MessageType::Chat, Some(vec![message_id]), None, None),
                Display::table("Info", messages::ChatRoom::get(ctx, room_id).message_info(ctx, &message), vec![
                    ("delete", Action::open("Delete", "delete", Activity::view(
                        Some(Action::run("Delete", move |ctx| {
                            messages::ChatRoom::get(ctx, room_id).instance(ctx)
                                .send(messages::ChatRoomAction::DeleteMessage(message_id));
                            Ok(Outcome::Back(pops))
                        })),
                        Some(Action::Cancel), None,
                        |_| ("Delete message".into(), None, vec![
                            Display::avatar(None, "delete", None),
                            Display::text("Are you sure you want to delete this message?"),
                        ]),
                    ))),
                    ("copy", Action::copy_text(message.text())),
                    ("profile", Action::open("View profile", "profile", Orange::contact_profile(ctx, message.author))),
                    ("report", Action::open("Report", "report", Orange::report_user(ctx, message.author))),
                ]),
            ])
        })
    }

    pub fn chat_info(ctx: &Context, room_id: Id) -> Activity {
        let air = ctx.air();
        Activity::view_and_edit(
            "Group info",
            Some(vec![
                air.instances::<messages::ChatRoom>().watch_instances(vec![room_id]),
                air.instances::<profile::PublicProfile>().watch_all(),
            ]),
            move |ctx| {
                let room = messages::ChatRoom::get(ctx, room_id);
                if !room.members.contains(&ctx.air().me()) {
                    return (None, vec![
                        Item::Display(Display::avatar(room.avatar(ctx), "group", None)),
                        Item::Display(Display::data_list(
                            room.title(ctx),
                            format!("This group had {} members", room.members.len()),
                            room.list_members(ctx, Orange::contact_profile),
                            vec![],
                        )),
                    ]);
                }
                let muted = room.is_muted(ctx);
                let (mute_title, mute_icon) = match muted {
                    true => ("Unmute group", "unmute"),
                    false => ("Mute group", "mute"),
                };
                (None, vec![
                    Item::Edit(Get::avatar("Group photo", "group", None), room.avatar(ctx).into()),
                    Item::Display(Display::actions(vec![
                        (mute_icon, Action::open(mute_title, mute_icon, Orange::mute(ctx, muted, move |ctx| {
                            let room = messages::ChatRoom::get(ctx, room_id);
                            (room.title(ctx), room.avatar(ctx), Visual::Icon("group".into()))
                        }, move |ctx, muted| messages::ChatRoom::get(ctx, room_id).set_muted(ctx, muted)))),
                        ("leave", Action::open("Leave group", "leave", Orange::leave_group(ctx, room_id))),
                    ])),
                    Item::Edit(Get::string("Group name", true, Vec::new(), None), room.title(ctx).into()),
                    Item::Display(Display::data_list(
                        "Group members",
                        format!("This group has {} members", room.members.len()),
                        room.list_members(ctx, Orange::contact_profile),
                        vec![("add", Action::open("Add Members", "add", Orange::add_members(ctx, room_id)))],
                    )),
                ])
            },
            move |ctx, values| {
                if messages::ChatRoom::get(ctx, room_id).members.contains(&ctx.air().me()) {
                    messages::ChatRoom::save(ctx, room_id, values)?;
                }
                Ok(())
            },
        )
    }

    pub fn mute(
        ctx: &Context, muted: bool,
        details: impl Fn(&Context) -> (String, Option<Image>, Visual) + 'static,
        set_muted: impl Fn(&Context, bool) + 'static,
    ) -> Activity {
        let (label, icon, completed, tone) = match muted {
            true => ("Unmute", "unmute", "unmuted", Tone::Success),
            false => ("Mute", "mute", "muted", Tone::Danger),
        };
        let (name, _, visual) = details(ctx);
        let done = Outcome::confirmation(
            format!("{name} {completed}"), format!("{name} has been {completed}."), visual, icon, tone,
        );
        Activity::view(
            Some(Action::run(label, move |ctx| {
                set_muted(ctx, !muted);
                Ok(done.clone())
            })),
            Some(Action::Cancel),
            None,
            move |ctx| {
                let (name, avatar, visual) = details(ctx);
                let fallback = match &visual {
                    Visual::Icon(icon) => icon.as_str(),
                    Visual::Identity(_) | Visual::Image(_) => "profile",
                };
                (format!("{label} {name}"), None, vec![
                    Display::avatar(avatar, fallback, Some((icon, tone))),
                    Display::text(format!("Are you sure you want to {icon} {name}?")),
                ])
            },
        )
    }

    pub fn leave_group(ctx: &Context, room_id: Id) -> Activity {
        let room = messages::ChatRoom::get(ctx, room_id);
        let name = room.title(ctx);
        let left = Outcome::confirmation(
            format!("{name} left"), format!("You left the group {name}."), Visual::Icon("group".into()), "leave", Tone::Danger,
        );
        Activity::view(
            Some(Action::run("Leave", move |ctx| {
                room.leave(ctx);
                Ok(left.clone())
            })),
            Some(Action::Cancel),
            None,
            move |ctx| {
                let room = messages::ChatRoom::get(ctx, room_id);
                let (name, avatar) = (room.title(ctx), room.avatar(ctx));
                ("Leave group".into(), None, vec![
                    Display::avatar(avatar, "group", Some(("leave", Tone::Danger))),
                    Display::text(format!("Are you sure you want to leave {name}?")),
                ])
            },
        )
    }

    pub fn new_message(ctx: &Context) -> Activity {
        Activity::collect(
            "New message",
            vec![Get::select(
                "Contacts", profile::Profile::selectable_contacts(ctx, &[]), 1..,
                vec![Action::open(
                    "New contact", "add_user", Orange::new_contact(ctx, |ctx, name| {
                        Outcome::Select(OrangeLinks::contact_item(ctx, name))
                    }),
                )],
            )],
            None,
            move |ctx, values| {
                let recipients = profile::Profile::selected(ctx, values[0].select());
                let room = messages::ChatRoom::start(ctx, recipients)?;
                Ok(Outcome::Open(Orange::chat_room(ctx, room.id)))
            },
        )
    }

    pub fn add_members(ctx: &Context, room_id: Id) -> Activity {
        let room = messages::ChatRoom::get(ctx, room_id);
        Activity::collect(
            "Add members",
            vec![Get::select(
                "Contacts", profile::Profile::selectable_contacts(ctx, &room.members), 1..,
                vec![Action::open(
                    "New contact", "add_user", Orange::new_contact(ctx, |ctx, name| {
                        Outcome::Select(OrangeLinks::contact_item(ctx, name))
                    }),
                )],
            )],
            None,
            move |ctx, values| {
                room.add_members(ctx, profile::Profile::selected(ctx, values[0].select()))?;
                Ok(Outcome::None)
            },
        )
    }

    pub fn search_messages(ctx: &Context) -> Activity {
        Activity::search(
            "Messages",
            "Search",
            messages::ChatRoom::search_items(ctx, Orange::chat_room),
            None,
        )
    }

    pub fn search_contacts(ctx: &Context) -> Activity {
        Activity::search(
            "Contacts",
            "Search",
            profile::Profile::search_items(ctx, Orange::contact_profile),
            None,
        )
    }

    pub fn contact_profile(ctx: &Context, target: Name) -> Activity {
        if target == ctx.air().me() {return Orange::profile_root(ctx);}
        Orange::public_profile(ctx, target)
    }

    pub fn public_profile(ctx: &Context, target: Name) -> Activity {
        let air = ctx.air();
        let me = air.me();
        Activity::view(
            None,
            None,
            Some(vec![
                air.instances::<profile::PublicProfile>().watch(move |profile| {
                    profile.name == target
                }),
                air.instances::<profile::Block>().watch(move |block| {
                    (block.blocker == me && block.blocked == target)
                        || (block.blocker == target && block.blocked == me)
                }),
                air.instances::<messages::Mute>().watch(move |mute| {
                    mute.muter == me && mute.muted == target
                }),
            ]),
            move |ctx| {
                let profile = profile::Profile::get(ctx, target);
                let actions = vec![
                    ("messages", Action::run("Message", move |ctx| {
                        let room = messages::ChatRoom::start(ctx, vec![target])?;
                        if !room.is_accepted(ctx) {room.respond(ctx, true);}
                        Ok(Outcome::Open(Orange::chat_room(ctx, room.id)))
                    })),
                    {
                        let muted = messages::Mute::is_muted(ctx, target);
                        let (label, icon) = if muted {("Unmute", "unmute")} else {("Mute", "mute")};
                        (icon, Action::open(label, icon, Orange::mute(ctx, muted, move |ctx| {
                            let profile = profile::Profile::get(ctx, target);
                            let avatar = profile.avatar_image();
                            (profile.username, avatar, Visual::Identity(target))
                        }, move |ctx, muted| messages::Mute::set(ctx, target, muted))))
                    },
                    match profile.is_blocked(ctx) {
                        true => ("unblock", Action::open("Unblock", "unblock", Orange::unblock(ctx, target))),
                        false => ("block", Action::open("Block", "block", Orange::block(ctx, target))),
                    },
                ];
                let content = vec![
                    Display::avatar(profile.avatar_image(), "profile", None),
                    Display::actions(actions),
                    Display::data(
                        "About me",
                        if profile.about.trim().is_empty() {"No bio yet.".into()} else {profile.about},
                        Vec::new(),
                    ),
                    Display::data("AirName", target.to_string(), vec![
                        ("copy", Action::copy_text(target.to_string())),
                        ("qr_code", Action::open("Display QR code", "qr_code", Orange::share_qr(target))),
                        ("report", Action::open("Report user", "report", Orange::report_user(ctx, target))),
                    ]),
                ];
                (profile.username, None, content)
            },
        )
    }

    pub fn block(ctx: &Context, target: Name) -> Activity {
        let name = profile::Profile::get(ctx, target).username;
        let done = Outcome::confirmation(
            format!("{name} blocked"), format!("{name} has been blocked."), Visual::Identity(target), "block", Tone::Danger,
        );
        Activity::view(
            Some(Action::run("Block", move |ctx| {
                profile::Block::set(ctx, target, true);
                Ok(done.clone())
            })),
            Some(Action::Cancel),
            None,
            move |ctx| {
                let profile = profile::Profile::get(ctx, target);
                let avatar = profile.avatar_image();
                let name = profile.username;
                (format!("Block {name}"), None, vec![
                    Display::avatar(avatar, "profile", Some(("block", Tone::Danger))),
                    Display::text(format!("Are you sure you want to block {name}?")),
                ])
            },
        )
    }

    pub fn unblock(ctx: &Context, target: Name) -> Activity {
        let name = profile::Profile::get(ctx, target).username;
        let done = Outcome::confirmation(
            format!("{name} unblocked"), format!("{name} has been unblocked."), Visual::Identity(target), "unblock", Tone::Success,
        );
        Activity::view(
            Some(Action::run("Unblock", move |ctx| {
                profile::Block::set(ctx, target, false);
                Ok(done.clone())
            })),
            Some(Action::Cancel),
            None,
            move |ctx| {
                let profile = profile::Profile::get(ctx, target);
                let avatar = profile.avatar_image();
                let name = profile.username;
                (format!("Unblock {name}"), None, vec![
                    Display::avatar(avatar, "profile", Some(("unblock", Tone::Success))),
                    Display::text(format!("Are you sure you want to unblock {name}?")),
                ])
            },
        )
    }

    pub fn new_contact(ctx: &Context, finish: fn(&Context, Name) -> Outcome) -> Activity {
        let scan = Activity::collect(
            "Scan QR Code",
            vec![Get::scan_qr("", Some(OrangeLinks::validator(ctx)))],
            Some("Scan an AirName QR code.".into()),
            move |ctx, values| {
                let target = OrangeLinks::resolve(ctx, values)?;
                profile::Profile::get(ctx, target);
                Ok(finish(ctx, target))
            },
        );
        Activity::collect(
            "New contact",
            vec![Get::string(
                "AirName", true, vec![Action::Paste, Action::open("Scan QR Code", "qr_code", scan)],
                Some(OrangeLinks::validator(ctx)),
            )],
            None,
            move |ctx, values| {
                let target = OrangeLinks::resolve(ctx, values)?;
                profile::Profile::get(ctx, target);
                Ok(finish(ctx, target))
            },
        )
    }

    pub fn link_to_device(ctx: &Context) -> Activity {
        let code = link::DeviceLink::offer(ctx, Orange::name());
        Activity::view(None, None, None, move |_| ("Link to device".into(), None, vec![
            Display::qr_code(code.clone(), "Scan to link your profile."),
        ]))
    }

    pub fn share_qr(target: Name) -> Activity {
        Activity::view(
            None, None, None,
            move |_| ("Share AirName".into(), None, vec![
                Display::qr_code(target.to_string(), "Scan to share this AirName."),
            ]),
        )
    }

    pub fn profiles_picker(ctx: &Context) -> Activity {
        let instances = ctx.accounts.profiles().iter().flat_map(|account| {
            let air = ctx.air_for(account);
            [
                match account.visibility {
                    profile::ProfileVisibility::Public => air.instances::<profile::PublicProfile>()
                        .watch_instances(vec![profile::PublicProfile::own(&air).id()]),
                    profile::ProfileVisibility::Private => air.instances::<profile::Profile>()
                        .watch_instances(vec![profile::Profile::open(&air, air.me()).id()]),
                },
                air.instances::<messages::ChatRoom>().watch_all(),
            ]
        }).collect();
        Activity::view(
            Some(Action::run("Create", |ctx| {
                ctx.accounts.create(ctx, profile::ProfileVisibility::Public);
                Ok(Outcome::None)
            })),
            Some(Action::open("Link", "link", Orange::scan_device_link())),
            Some(instances),
            |ctx| {
                let items = ctx.accounts.profile_items(ctx).into_iter().enumerate().map(|(index, mut item)| {
                    item.subtitle = match &item.visual {
                        Some(Visual::Identity(name)) => Some(profile::Profile::short_name(*name)),
                        _ => None,
                    };
                    if item.action.is_some() {
                        item.action = Some(Action::open(
                            "Switch profile", "profile", Orange::switch_profile(ctx, index),
                        ));
                    }
                    item
                }).collect();
                ("Profiles".into(), None, vec![Display::list(items, None)])
            },
        )
    }

    pub fn switch_profile(_ctx: &Context, index: usize) -> Activity {
        Activity::view(
            Some(Action::run("Switch", move |ctx| {
                ctx.accounts.switch(index, &ctx.hardware);
                Ok(Outcome::None)
            })),
            Some(Action::Cancel),
            None,
            move |ctx| {
                let profiles = ctx.accounts.profiles();
                let Some(account) = profiles.get(index) else {return ("Switch profile".into(), None, vec![]);};
                let air = ctx.air_for(account);
                profile::PublicProfile::own(&air);
                let target = profile::Profile::for_air(&air, air.me());
                ("Switch profile".into(), None, vec![
                    Display::avatar(target.avatar_image(), "profile", Some(("change_user", Tone::Success))),
                    Display::text(format!("Switch to {}", target.username)),
                ])
            },
        )
    }

    pub fn scan_device_link() -> Activity {
        Activity::collect(
            "Link to device",
            vec![Get::scan_qr("", None)],
            Some("Scan the Link to device code shown in My Profile on your other device.".into()),
            |ctx, values| {
                let Value::String(code) = &values[0] else {return Err("Scan a valid Link to device QR code.".into());};
                link::DeviceLink::receive(ctx, code, Orange::name())?;
                Ok(Outcome::Open(Activity::view(
                    None, None, None,
                    |_| ("Link to device".into(), None, vec![Display::text("Linking profile...")]),
                )))
            },
        )
    }

    pub fn report_user(ctx: &Context, subject: Name) -> Activity {
        let owner = ctx.air().me();
        Activity::collect(
            "Report",
            vec![
                Get::choice("Why are you reporting this?", ModerationConfig::reasons()
                    .into_iter().map(|reason| (reason, "")).collect()),
                Get::string("Details (optional)", false, Vec::new(), Some(Rc::new(|value| {
                    if let Value::String(details) = value && details.trim().chars().count() > 8000 {
                        return Err("Keep details to 8,000 characters or fewer.".into());
                    }
                    Ok(())
                }))),
            ],
            Some(
                "Your AirName, the reported AirName, and your report details will be sent \
                 to the Orange moderation team.".into(),
            ),
            move |ctx, values| {
                if let Value::String(details) = &values[1] {
                    Orange::moderation().submit(
                        &ctx.air(), owner, subject, ReportKind::User,
                        ModerationConfig::reasons()[values[0].choice()], details,
                    )?;
                    return Ok(Outcome::confirmation(
                        "Report submitted",
                        "Your report will be delivered to the Orange moderation team when connected.",
                        Visual::Identity(subject), "check", Tone::Success,
                    ));
                }
                Ok(Outcome::None)
            },
        )
    }

    pub fn ban_notice(reason: Option<String>) -> Activity {
        let reason = reason.unwrap_or_else(|| "Your account has been restricted.".into());
        Activity::view(
            None,
            None,
            None,
            move |_| ("Messaging ban".into(), None, vec![
                Display::text("You have been banned"),
                Display::data("Reason", reason.clone(), Vec::new()),
                Display::text("You can still use Orange, but you can’t send messages."),
                Display::data(
                    "Appeal",
                    "If you think this decision is a mistake, submit an appeal for \
                     the Orange moderation team to review.",
                    vec![("info", Action::open("Appeal ban", "info", Orange::appeal_ban()))],
                ),
            ]),
        )
    }

    pub fn appeal_ban() -> Activity {
        Activity::collect(
            "Appeal",
            vec![
                Get::string("Reason", true, Vec::new(), None),
                Get::string("Details", true, Vec::new(), None),
            ],
            Some("Your AirName and appeal details will be sent to the Orange moderation team.".into()),
            |_, _| Ok(Outcome::confirmation(
                "Appeal queued",
                "Your submission is queued for the Orange moderation team.\n\
                 Delivery requires a connection. This page will update when your submission is received.",
                Visual::Icon("info".into()),
                "check",
                Tone::Success,
            )),
        )
    }

    pub fn terms_activity() -> Activity {
        let content: Vec<_> = Orange::terms().unwrap_or_default().into_iter()
            .map(|(label, body)| Display::data(label, body, Vec::new())).collect();
        Activity::view(
            Some(Action::run("Agree", |ctx| {
                profile::Profile::accept_terms(ctx);
                Ok(Outcome::None)
            })),
            None,
            None,
            move |_| ("Terms of Use".into(), None, content.clone()),
        )
    }
}


pub struct OrangeLinks;

impl OrangeLinks {
    pub fn url(name: Name) -> String {format!("https://orange.me/invite.html?name={name}")}

    pub fn parse(value: &str) -> Option<Name> {
        let trimmed = value.trim();
        if let Some(name) = [
            "https://orange.me/invite.html?name=",
            "https://www.orange.me/invite.html?name=",
            "orange-contact://contact/",
        ].iter().find_map(|prefix| trimmed.strip_prefix(prefix)) {
            if name.len() != 66 || !name.bytes().all(|byte| byte.is_ascii_hexdigit()) {return None;}
            let parsed: Name = name.parse().ok()?;
            return (parsed.to_string() == name).then_some(parsed);
        }
        trimmed.parse().ok()
    }

    pub fn validator(ctx: &Context) -> ValidateFn {
        let ctx = ctx.clone();
        Rc::new(move |value| {
            let Value::String(input) = value else {return Err(String::new());};
            let name = OrangeLinks::parse(input)
                .ok_or_else(|| "Enter a valid AirName or contact link.".to_string())?;
            profile::Profile::validate_contact(&ctx, name).map(|_| ())
        })
    }

    pub fn resolve(ctx: &Context, values: &[Value]) -> Result<Name, String> {
        let Some(Value::String(input)) = values.first() else {
            return Err("Enter a valid AirName or contact link.".into());
        };
        let name = OrangeLinks::parse(input)
            .ok_or_else(|| "Enter a valid AirName or contact link.".to_string())?;
        profile::Profile::validate_contact(ctx, name)
    }

    pub fn contact_item(ctx: &Context, name: Name) -> ListItem {
        ListItem {
            id: Id::hash(&name), title: profile::Profile::short_name(name),
            subtitle: Some(profile::Profile::get(ctx, name).username), secondary: None,
            visual: Some(Visual::Identity(name)), badge: false, flair: None, action: None,
        }
    }
}
