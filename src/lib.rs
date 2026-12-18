use pelican_chk::{
    chk::*, include_dir, moderation::{contracts::{ReportKind, UserReport}, ModerationConfig},
    Application, Color, Drawable, PelicanApplication, NativeContext,
    SelectionItemFn, Theme,
};

use std::rc::Rc;

pelican_chk::run!(Orange);

pub struct Orange;

impl PelicanApplication for Orange {
    fn name() -> String {"orange".into()}

    fn new(ctx: &mut NativeContext) -> impl Drawable {
        ctx.set_resource(OrangeLinks::selection_item as SelectionItemFn);
        let assets = vec![include_dir::include_dir!("$CARGO_MANIFEST_DIR/resources")];
        Application::new::<Orange>(ctx, Theme::dark(&assets, Color::from_hex("#eb343a", 255)))
    }
}

impl Orange {
    pub fn messages_root(ctx: &Context) -> Activity {
        let air = ctx.air();
        Activity::view(
            "Messages",
            Some(Action::run("New message", |ctx| Ok(Outcome::Open(Orange::new_message(ctx))))),
            None,
            Some(("search", Action::run("Search", |ctx| Ok(Outcome::Open(Orange::search_messages(ctx)))), false)),
            Some(vec![
                air.instances::<messages::ChatRoom>().boxed(),
                air.instances::<profile::Profile>().boxed(),
                air.instances::<profile::PublicProfile>().boxed(),
                air.instances::<messages::Mute>().boxed(),
            ]),
            |ctx| vec![Display::list(
                messages::ChatRoom::list_recent_messages(ctx, Orange::chat_room),
                Some("No messages yet.\nGet started by messaging a friend.".into()),
            )],
        )
    }

    pub fn contacts_root(ctx: &Context) -> Activity {
        let air = ctx.air();
        Activity::view(
            "Contacts",
            Some(Action::open("New contact", "add_user", Orange::new_contact(|ctx, name| {
                Outcome::Open(Orange::contact_profile(ctx, name))
            }))),
            None,
            Some(("search", Action::run("Search", |ctx| Ok(Outcome::Open(Orange::search_contacts(ctx)))), false)),
            Some(vec![
                air.instances::<profile::Profile>().boxed(),
                air.instances::<profile::PublicProfile>().boxed(),
                air.instances::<profile::Block>().boxed(),
            ]),
            |ctx| vec![Display::list(
                messages::ChatRoom::list_contacts(ctx, Orange::contact_profile),
                Some("No contacts yet.\nGet started by adding a friend.".into()),
            )],
        )
    }

    pub fn profile_root(ctx: &Context) -> Activity {
        let air = ctx.air();
        Activity::view_and_edit(
            "My Profile",
            Some((
                "accounts",
                Action::run("Profiles", |ctx| Ok(Outcome::Open(Orange::profiles_picker(ctx)))),
                ctx.accounts.has_other_unread(ctx),
            )),
            Some(vec![
                air.instances::<profile::Profile>().boxed(),
                air.instances::<profile::PublicProfile>().boxed(),
            ]),
            |ctx| {
                let profile = profile::Profile::me(ctx);
                let invite_url = OrangeLinks::url(profile.name);
                let airname = profile.name.to_string();
                vec![
                    Item::Edit(Get::avatar("Avatar", Some("avatars")), profile.avatar_image().into()),
                    Item::Edit(Get::string("Username", true, Vec::new(), None), profile.username.into()),
                    Item::Edit(Get::string("About me", false, Vec::new(), None), profile.about.into()),
                    Item::Display(Display::data("AirName", airname.clone(), vec![
                        ("copy", Action::copy_text(airname)),
                        ("qr_code", Action::open("Display QR code", "qr_code", Orange::share_qr(profile.name))),
                        ("send", Action::share_text(invite_url)),
                        ("link", Action::run("Link to device", |ctx| Ok(Outcome::Open(Orange::link_to_device(ctx))))),
                    ])),
                ]
            },
            |ctx, values| {
                let me = ctx.air().me();
                profile::Profile::save(ctx, me, values)
            },
        )
    }

    pub fn chat_request(ctx: &Context, room: messages::ChatRoom) -> Activity {
        let room_id = room.id;
        let me = ctx.air().me();
        let (sender, visual) = if room.is_group() {
            (room.title(ctx), Visual::Icon("group".into()))
        } else {
            let other = room.members.iter().copied().find(|&m| m != me).unwrap_or(me);
            let name = if profile::Profile::is_public(ctx, other) {
                profile::Profile::get(ctx, other).username
            } else {
                profile::Profile::short_name(other)
            };
            (name, Visual::Identity(other))
        };
        let accept = room.clone();
        let decline = room.clone();
        let declined = Outcome::success(
            "Request declined",
            format!("Declined message request from {sender}."),
            visual,
            "cancel",
            Tone::Danger,
        );
        let air = ctx.air();
        let instances = vec![
            air.instances::<messages::ChatRoom>().boxed(),
            air.instances::<profile::Profile>().boxed(),
            air.instances::<profile::PublicProfile>().boxed(),
        ];
        Activity::view(
            "Message request",
            Some(Action::run("Accept", move |ctx| {
                accept.respond(ctx, true);
                Ok(Outcome::Open(Orange::chat_room(ctx, accept.id)))
            })),
            Some(Action::run("Decline", move |ctx| {
                decline.respond(ctx, false);
                Ok(declined.clone())
            })),
            None,
            Some(instances),
            move |ctx| {
                let room = messages::ChatRoom::get(ctx, room_id);
                let me = ctx.air().me();
                let sender = if room.is_group() {
                    room.title(ctx)
                } else {
                    let other = room.members.iter().copied().find(|&m| m != me).unwrap_or(me);
                    if profile::Profile::is_public(ctx, other) {
                        profile::Profile::get(ctx, other).username
                    } else {
                        profile::Profile::short_name(other)
                    }
                };
                let avatar = room.avatar(ctx);
                vec![
                    Display::avatar(avatar, "envelope", Tone::Brand),
                    Display::text(format!("You received a message request from\n{sender}")),
                ]
            },
        )
    }

    pub fn chat_room(ctx: &Context, room_id: Id) -> Activity {
        let room = messages::ChatRoom::get(ctx, room_id);
        if !room.is_accepted(ctx) {return Orange::chat_request(ctx, room);}
        room.mark_read(ctx);
        let info = if room.is_group() {
            Action::run("Info", move |ctx| Ok(Outcome::Open(Orange::chat_info(ctx, room_id))))
        } else {
            let me = ctx.air().me();
            let other = room.members.iter().copied().find(|&member| member != me).unwrap_or(me);
            Action::run("Info", move |ctx| Ok(Outcome::Open(Orange::contact_profile(ctx, other))))
        };
        Activity::view_and_input(
            room.title(ctx),
            Some(("info", info, false)),
            vec![Display::messages(room_id, None, Some(Rc::new(move |ctx, msg| {
                Action::open("Message", "info", Orange::message_details(
                    ctx, &messages::ChatRoom::get(ctx, room_id), msg,
                ))
            })))],
            "Message",
            vec![Action::PickImage, Action::TakePhoto, Action::PickVideo, Action::PickGif],
            move |ctx, value| room.send_message(ctx, value),
        )
    }

    pub fn message_details(
        ctx: &Context, room: &messages::ChatRoom, message: messages::Message,
    ) -> Activity {
        let room_id = room.id;
        let air = ctx.air();
        let instances = vec![
            air.instances::<messages::ChatRoom>().boxed(),
            air.instances::<profile::Profile>().boxed(),
            air.instances::<profile::PublicProfile>().boxed(),
        ];
        Activity::view("Message info", None, None, None, Some(instances), move |ctx| {
            let room = messages::ChatRoom::get(ctx, room_id);
            vec![
                Display::messages(room_id, Some(vec![message.id]), None),
                Display::table("Info", room.message_info(ctx, &message), vec![
                    ("delete", Action::send("Delete", room.instance(ctx), messages::ChatRoomAction::DeleteMessage(message.id))),
                    ("copy", Action::copy_text(message.text())),
                    ("profile", Action::open("View profile", "profile", Orange::contact_profile(ctx, message.author))),
                    ("report", Action::open("Report", "report", Orange::report_user(ctx, message.author))),
                ]),
            ]
        })
    }

    pub fn chat_info(ctx: &Context, room_id: Id) -> Activity {
        let air = ctx.air();
        Activity::view_and_edit(
            "Group info",
            None,
            Some(vec![
                air.instances::<messages::ChatRoom>().boxed(),
                air.instances::<profile::Profile>().boxed(),
                air.instances::<profile::PublicProfile>().boxed(),
            ]),
            move |ctx| {
                let room = messages::ChatRoom::get(ctx, room_id);
                let me = ctx.air().me();
                if !room.members.contains(&me) {
                    let mut members = room.list_members(ctx, Orange::contact_profile);
                    members.push(ListItem {
                        id: Id::hash(&me), title: format!("{} (You)", profile::Profile::get(ctx, me).username),
                        subtitle: Some(profile::Profile::short_name(me)), secondary: Some("Left".into()),
                        visual: Some(Visual::Identity(me)), badge: false, flair: None,
                        action: Some(Action::run("Open", move |ctx| {
                            Ok(Outcome::Open(Orange::contact_profile(ctx, me)))
                        })),
                    });
                    return vec![
                        Item::Display(Display::avatar(room.avatar(ctx), "leave", Tone::Danger)),
                        Item::Display(Display::data_list(
                            room.title(ctx),
                            format!("This group had {} members", room.members.len()),
                            room.list_members(ctx, Orange::contact_profile),
                            vec![],
                        )),
                    ];
                }
                let name = room.title(ctx);
                let muted = room.is_muted(ctx);
                let (mute_title, mute_icon) = match muted {
                    true => ("Unmute group", "unmute"),
                    false => ("Mute group", "mute"),
                };
                let mute_activity = Orange::mute(ctx, muted, move |ctx| {
                    let room = messages::ChatRoom::get(ctx, room_id);
                    (room.title(ctx), room.avatar(ctx), Visual::Icon("group".into()))
                }, move |ctx, muted| messages::ChatRoom::get(ctx, room_id).set_muted(ctx, muted));
                vec![
                    Item::Edit(Get::avatar("Group photo", None), room.avatar(ctx).into()),
                    Item::Display(Display::actions(vec![
                        (mute_icon, Action::open(mute_title, mute_icon, mute_activity)),
                        ("leave", Action::open("Leave group", "leave", Orange::leave_group(ctx, room_id))),
                    ])),
                    Item::Edit(Get::string("Group name", true, Vec::new(), None), name.into()),
                    Item::Display(Display::data_list(
                        "Group members",
                        format!("This group has {} members", room.members.len()),
                        room.list_members(ctx, Orange::contact_profile),
                        vec![("add", Action::open("Add Members", "add", Orange::add_members(ctx, room_id)))],
                    )),
                ]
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
        let done = Outcome::success(
            format!("{name} {completed}"), format!("{name} has been {completed}."), visual, icon, tone,
        );
        Activity::view(
            format!("{label} {name}"),
            Some(Action::run(label, move |ctx| {
                set_muted(ctx, !muted);
                Ok(done.clone())
            })),
            Some(Action::Cancel),
            None,
            None,
            move |ctx| {
                let (name, avatar, _) = details(ctx);
                vec![
                    Display::avatar(avatar, icon, tone),
                    Display::text(format!("Are you sure you want to {icon} {name}?")),
                ]
            },
        )
    }

    pub fn leave_group(ctx: &Context, room_id: Id) -> Activity {
        let room = messages::ChatRoom::get(ctx, room_id);
        let name = room.title(ctx);
        let left = Outcome::success(
            format!("{name} left"), format!("You left the group {name}."), Visual::Icon("group".into()), "leave", Tone::Danger,
        );
        Activity::view(
            "Leave group",
            Some(Action::run("Leave", move |ctx| {
                room.leave(ctx);
                Ok(left.clone())
            })),
            Some(Action::Cancel),
            None,
            None,
            move |ctx| {
                let room = messages::ChatRoom::get(ctx, room_id);
                let (name, avatar) = (room.title(ctx), room.avatar(ctx));
                vec![
                    Display::avatar(avatar, "leave", Tone::Danger),
                    Display::text(format!("Are you sure you want to leave {name}?")),
                ]
            },
        )
    }

    pub fn new_message(ctx: &Context) -> Activity {
        Activity::collect(
            "New message",
            vec![Get::select(
                "Contacts", profile::Profile::selectable_contacts(ctx, &[]), 1..,
                vec![Action::open(
                    "New contact", "add_user", Orange::new_contact(|_, _| Outcome::None),
                )],
            )],
            None,
            move |ctx, values| {
                let recipients = profile::Profile::selected(ctx, values[0].select());
                let room = messages::ChatRoom::start(ctx, recipients);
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
                    "New contact", "add_user", Orange::new_contact(|_, _| Outcome::None),
                )],
            )],
            None,
            move |ctx, values| {
                room.add_members(ctx, profile::Profile::selected(ctx, values[0].select()));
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
        if profile::Profile::is_public(ctx, target) {Orange::public_profile(ctx, target)}
        else {Orange::private_profile(ctx, target)}
    }

    pub fn public_profile(ctx: &Context, target: Name) -> Activity {
        let air = ctx.air();
        Activity::view("View profile", None, None, None, Some(vec![
            air.instances::<profile::Profile>().boxed(),
            air.instances::<profile::PublicProfile>().boxed(),
            air.instances::<profile::Block>().boxed(),
            air.instances::<messages::Mute>().boxed(),
        ]), move |ctx| {
            let profile = profile::Profile::get(ctx, target);
            let actions = vec![
                ("messages", Action::run("Message", move |ctx| {
                    let room = messages::ChatRoom::start(ctx, vec![target]);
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
            vec![
                Display::avatar(profile.avatar_image(), "profile", Tone::Default),
                Display::actions(actions),
                Display::data("Username", profile.username, Vec::new()),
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
            ]
        })
    }

    pub fn private_profile(ctx: &Context, target: Name) -> Activity {
        let air = ctx.air();
        Activity::view_and_edit("Contact info", None, Some(vec![
            air.instances::<profile::Profile>().boxed(),
            air.instances::<profile::PublicProfile>().boxed(),
            air.instances::<profile::Block>().boxed(),
            air.instances::<messages::Mute>().boxed(),
        ]), move |ctx| {
            let profile = profile::Profile::get(ctx, target);
            let actions = vec![
                ("messages", Action::run("Message", move |ctx| {
                    let room = messages::ChatRoom::start(ctx, vec![target]);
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
            vec![
                Item::Edit(Get::avatar("Avatar", Some("avatars")), profile.avatar_image().into()),
                Item::Display(Display::actions(actions)),
                Item::Edit(Get::string("Username", true, Vec::new(), None), profile.username.into()),
                Item::Edit(Get::string("About me", false, Vec::new(), None), profile.about.into()),
                Item::Display(Display::data("AirName", target.to_string(), vec![
                    ("copy", Action::copy_text(target.to_string())),
                    ("qr_code", Action::open("Display QR code", "qr_code", Orange::share_qr(target))),
                    ("report", Action::open("Report user", "report", Orange::report_user(ctx, target))),
                ])),
            ]
        }, move |ctx, values| profile::Profile::save(ctx, target, values))
    }

    pub fn block(ctx: &Context, target: Name) -> Activity {
        let name = profile::Profile::get(ctx, target).username;
        let done = Outcome::success(
            format!("{name} blocked"), format!("{name} has been blocked."), Visual::Identity(target), "block", Tone::Danger,
        );
        Activity::view(
            format!("Block {name}"),
            Some(Action::run("Block", move |ctx| {
                profile::Block::set(ctx, target, true);
                Ok(done.clone())
            })),
            Some(Action::Cancel),
            None,
            None,
            move |ctx| {
                let profile = profile::Profile::get(ctx, target);
                let avatar = profile.avatar_image();
                let name = profile.username;
                vec![
                    Display::avatar(avatar, "block", Tone::Danger),
                    Display::text(format!("Are you sure you want to block {name}?")),
                ]
            },
        )
    }

    pub fn unblock(ctx: &Context, target: Name) -> Activity {
        let name = profile::Profile::get(ctx, target).username;
        let done = Outcome::success(
            format!("{name} unblocked"), format!("{name} has been unblocked."), Visual::Identity(target), "unblock", Tone::Success,
        );
        Activity::view(
            format!("Unblock {name}"),
            Some(Action::run("Unblock", move |ctx| {
                profile::Block::set(ctx, target, false);
                Ok(done.clone())
            })),
            Some(Action::Cancel),
            None,
            None,
            move |ctx| {
                let profile = profile::Profile::get(ctx, target);
                let avatar = profile.avatar_image();
                let name = profile.username;
                vec![
                    Display::avatar(avatar, "unblock", Tone::Success),
                    Display::text(format!("Are you sure you want to unblock {name}?")),
                ]
            },
        )
    }

    pub fn new_contact(finish: fn(&Context, Name) -> Outcome) -> Activity {
        let scan = Activity::collect(
            "Scan QR Code",
            vec![Get::scan_qr("", Some(OrangeLinks::validator()))],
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
                Some(OrangeLinks::validator()),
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
        let code = link::DeviceLink::offer(ctx, <Orange as PelicanApplication>::name());
        Activity::view("Link to device", None, None, None, None, move |_| vec![
            Display::qr_code(code.clone(), "Scan to link your profile."),
        ])
    }

    pub fn share_qr(target: Name) -> Activity {
        Activity::view(
            "Share AirName", None, None, None, None,
            move |_| vec![Display::qr_code(target.to_string(), "Scan to share this AirName.")],
        )
    }

    pub fn profiles_picker(ctx: &Context) -> Activity {
        let instances = ctx.accounts.profiles().iter().flat_map(|account| {
            let air = ctx.air_for(account);
            [
                air.instances::<profile::Profile>().boxed(),
                air.instances::<profile::PublicProfile>().boxed(),
                air.instances::<messages::ChatRoom>().boxed(),
            ]
        }).collect();
        Activity::view(
            "Profiles",
            Some(Action::open("Create", "add", Orange::create_profile())),
            Some(Action::open("Link", "link", Orange::scan_device_link())),
            None,
            Some(instances),
            |ctx| {
                let items = ctx.accounts.profile_items(ctx).into_iter().enumerate().map(|(index, mut item)| {
                    if item.action.is_some() {
                        item.action = Some(Action::open(
                            "Switch profile", "profile", Orange::switch_profile(ctx, index),
                        ));
                    }
                    item
                }).collect();
                vec![Display::list(items, None)]
            },
        )
    }

    pub fn switch_profile(_ctx: &Context, index: usize) -> Activity {
        Activity::view(
            "Switch profile",
            Some(Action::run("Switch", move |ctx| {
                ctx.accounts.switch(index, &ctx.hardware);
                Ok(Outcome::None)
            })),
            Some(Action::Cancel),
            None,
            None,
            move |ctx| {
                let profiles = ctx.accounts.profiles();
                let Some(account) = profiles.get(index) else {return vec![];};
                let air = ctx.air_for(account);
                if account.visibility == profile::ProfileVisibility::Public {profile::PublicProfile::own(&air);}
                let target = profile::Profile::for_air(&air, air.me());
                vec![
                    Display::avatar(target.avatar_image(), "accounts", Tone::Default),
                    Display::text(format!("Switch to {}", target.username)),
                ]
            },
        )
    }

    pub fn create_profile() -> Activity {
        Activity::collect(
            "New profile",
            vec![Get::choice("New Profile", vec![
                ("Private", "Your profile details stay private. Others can personalize how you appear to them."),
                ("Public", "Anyone can view your profile information. Updates are visible to other people."),
            ])],
            None,
            |ctx, values| {
                ctx.accounts.create(ctx, [
                    profile::ProfileVisibility::Private, profile::ProfileVisibility::Public,
                ][values[0].choice()]);
                Ok(Outcome::None)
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
                link::DeviceLink::receive(ctx, code, <Orange as PelicanApplication>::name())?;
                Ok(Outcome::Open(Activity::view(
                    "Link to device", None, None, None, None, |_| vec![Display::text("Linking profile...")],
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
                    ModerationConfig {
                        id: Id::hash("Orange.Moderation"),
                        app_name: <Orange as PelicanApplication>::name(),
                        authority: Some(env!("ORANGE_MODERATOR_AIRNAME").parse().unwrap()),
                        recipient: "ella@orange.me".into(),
                    }.submit(
                        &ctx.air(), owner, subject, ReportKind::User,
                        ModerationConfig::reasons()[values[0].choice()], details,
                    )?;
                    return Ok(Outcome::success(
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
            "Messaging ban",
            None,
            None,
            None,
            None,
            move |_| vec![
                Display::text("You have been banned"),
                Display::data("Reason", reason.clone(), Vec::new()),
                Display::text("You can still use Orange, but you can’t send messages."),
                Display::data(
                    "Appeal",
                    "If you think this decision is a mistake, submit an appeal for \
                     the Orange moderation team to review.",
                    vec![("info", Action::open("Appeal ban", "info", Orange::appeal_ban()))],
                ),
            ],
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
            |_, _| Ok(Outcome::success(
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
            "Terms of Use",
            Some(Action::run("Agree", |ctx| {
                profile::Profile::accept_terms(ctx);
                Ok(Outcome::None)
            })),
            None,
            None,
            None,
            move |_| content.clone(),
        )
    }
}

impl App for Orange {
    fn roots(ctx: &Context) -> Vec<Root> {
        for account in ctx.accounts.profiles() {ctx.air_for(&account).instances::<UserReport>();}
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

    pub fn validator() -> ValidateFn {
        Rc::new(|value| {
            let Value::String(input) = value else {return Err(String::new());};
            OrangeLinks::parse(input).map(|_| ())
                .ok_or_else(|| "Enter a valid AirName or contact link.".into())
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

    pub fn selection_item(ctx: &Context, input: &str) -> ListItem {
        let name = OrangeLinks::parse(input).unwrap();
        ListItem {
            id: Id::hash(&name), title: profile::Profile::short_name(name),
            subtitle: Some(profile::Profile::get(ctx, name).username), secondary: None,
            visual: Some(Visual::Identity(name)), badge: false, flair: None, action: None,
        }
    }
}
