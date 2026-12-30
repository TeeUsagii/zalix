//! Thanh điều hướng dọc 64px bên trái của Zalix (GPUI).
//!
//! - Trên cùng: Avatar chính mình (`42×42` tròn + chấm online xanh `10px`) bấm mở thẻ hồ sơ cá nhân
//!   qua `social_actions::open_person_card`.
//! - Đúng 4 tab điều hướng (`RAIL_TABS`):
//!   0: Tin nhắn (`Chat` + huy hiệu đỏ tổng chưa đọc `99+`)
//!   1: Bạn bè (`UserPlus` — tự nạp danh bạ & lời mời khi bấm)
//!   2: Thông báo (`Bell` + huy hiệu đỏ thông báo chưa xem — tự nạp thông báo khi bấm)
//!   4: Thùng rác (`Trash` + huy hiệu phụ số tin trong thùng rác — tự làm mới bộ đệm khi bấm)
//! - Dưới cùng: `flex_1()` spacer, lối tắt **Tài liệu của tôi** (`Cloud`) rồi nút **Thiết lập Zalix** (`Settings`), cùng cỡ 42×42 bo 11px.

use std::rc::Rc;
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

use gpui::prelude::*;
use gpui::AnimationExt as _;
use crate::ui::zoom::px;
use gpui::{
    AnyElement, App, AsyncApp, ElementId, Entity, FontWeight, Hsla, MouseButton, SharedString,
    Window, div,
};
use gpui_component::tooltip::Tooltip;

use crate::api;
use crate::app::{AppEvent, AppStore, chat_actions, social_actions, spawn_bg};
use crate::i18n::{Lang, t};
use crate::system::profiles::{self, MAX_PROFILES, ProfileMenuItem};
use crate::system::tray::badge_label;
use crate::system::window_state::NavRailPosition;
use crate::ui::common::{count_badge, render_avatar};
use crate::ui::icons::{IconKind, icon, icon_state};
use crate::ui::theme::{GLASS_METRICS, GLASS_RADII, Palette, hex, hexa, palette};

/// Chiều cao thanh Floating Dock khi đặt Navigation Rail ở dưới cùng.
pub const BOTTOM_DOCK_HEIGHT: f32 = 46.0;

/// 4 tab thanh điều hướng trái: Tin nhắn · Bạn bè · Thông báo · Thùng rác.
#[allow(dead_code)]
pub const RAIL_TABS: &[(usize, &str, &str)] = &[
    (0, "Tin nhắn", "chat"),
    (1, "Bạn bè", "user-plus"),
    (2, "Thông báo", "bell"),
    (4, "Thùng rác", "trash"),
];

pub fn rail_tab_label(tab: usize, lang: Lang) -> &'static str {
    match tab {
        0 => t(lang, "Tin nhắn", "Messages"),
        1 => t(lang, "Bạn bè", "Contacts"),
        2 => t(lang, "Thông báo", "Notifications"),
        4 => t(lang, "Tin nhắn thu hồi & Thùng rác", "Recalled & Trash"),
        _ => t(lang, "Tin nhắn", "Messages"),
    }
}

fn format_badge(n: i64) -> Option<String> {
    if n <= 0 {
        None
    } else if n > 99 {
        Some("99+".to_string())
    } else {
        Some(n.to_string())
    }
}

#[allow(clippy::too_many_arguments)]
fn rail_nav_btn(
    id: &'static str,
    tooltip: &'static str,
    kind: IconKind,
    icon_size: f32,
    radius_px: f32,
    active: bool,
    studio: bool,
    pos: NavRailPosition,
    badge: Option<String>,
    subtle_badge: bool,
    pal: Palette,
    on_click: impl Fn(&mut Window, &mut App) + 'static,
) -> AnyElement {
    let (bg, border, icon_color, hover_bg) = if studio {
        if active {
            (
                pal.accent_soft,
                pal.accent_border,
                pal.accent_fg,
                pal.accent_soft,
            )
        } else {
            (
                pal.interactive_bg,
                pal.specular_border,
                pal.text2,
                pal.interactive_hover,
            )
        }
    } else if active {
        (
            if pal.is_dark {
                pal.interactive_active
            } else {
                pal.elevated_bg
            },
            pal.specular_elevated,
            pal.accent_fg,
            if pal.is_dark {
                pal.interactive_active
            } else {
                pal.elevated_bg
            },
        )
    } else {
        (
            gpui::transparent_black(),
            gpui::transparent_black(),
            pal.text2,
            pal.interactive_hover,
        )
    };
    let _ = radius_px;

    let is_bottom = pos == NavRailPosition::Bottom;
    let btn_sz = if is_bottom { 36.0 } else { 40.0 };
    let eff_icon_size = if is_bottom {
        (icon_size - 2.0).max(16.0)
    } else {
        icon_size
    };

    let mut btn = div()
        .id(id)
        .relative()
        .size(px(btn_sz))
        .rounded(px(if is_bottom { 10.0 } else { GLASS_RADII.card }))
        .bg(bg)
        .border_1()
        .border_color(border)
        .when(active && !studio, |d| d.shadow(pal.card_shadow()))
        .flex()
        .items_center()
        .justify_center()
        .flex_shrink_0()
        .cursor_pointer()
        .hover(move |s| s.bg(hover_bg))
        .tooltip(move |window, cx| Tooltip::new(tooltip).build(window, cx))
        .on_click(move |_, window, cx| {
            cx.stop_propagation();
            on_click(window, cx);
        })
        .when(active && !studio, |d| {
            let indicator = match pos {
                NavRailPosition::Left => div()
                    .absolute()
                    .left(px(-1.0))
                    .top(px(11.0))
                    .w(px(3.0))
                    .h(px(16.0))
                    .rounded_full()
                    .bg(pal.accent),
                NavRailPosition::Right => div()
                    .absolute()
                    .right(px(-1.0))
                    .top(px(11.0))
                    .w(px(3.0))
                    .h(px(16.0))
                    .rounded_full()
                    .bg(pal.accent),
                NavRailPosition::Bottom => div()
                    .absolute()
                    .bottom(px(-1.0))
                    .left(px(10.0))
                    .w(px(14.0))
                    .h(px(2.5))
                    .rounded_full()
                    .bg(pal.accent),
            };
            d.child(indicator)
        })
        .child(icon_state(kind, active, eff_icon_size, icon_color));

    if let Some(label) = badge {
        if subtle_badge {
            let (badge_bg, badge_fg) = (pal.interactive_active, pal.text2);
            btn = btn.child(
                div()
                    .absolute()
                    .top(px(2.0))
                    .right(px(2.0))
                    .child(
                        count_badge(label, badge_bg, badge_fg, false)
                            .h(px(15.0))
                            .min_w(px(15.0))
                            .text_size(px(9.0))
                            .line_height(px(9.0)),
                    ),
            );
        } else {
            btn = btn.child(
                div()
                    .absolute()
                    .top(px(1.0))
                    .right(px(1.0))
                    .child(
                        count_badge(label, pal.badge, hex(0xffffff), true)
                            .border_1()
                            .border_color(pal.island_bg),
                    ),
            );
        }
    }

    btn.into_any_element()
}

/// Dựng thanh điều hướng dọc 64px bên trái (đúng 4 tab + avatar trên cùng + Cloud & Thiết lập dưới cùng).
pub fn render_rail(store: &Entity<AppStore>, _window: &mut Window, cx: &mut App) -> AnyElement {
    let (
        lang,
        pal,
        rail_pos,
        my_uid,
        avatar,
        me_name,
        current_tab,
        total_unread,
        unseen_notifs,
        trash_count,
        settings_open,
        has_update_notice,
        update_ready,
        update_version,
        cloud_active,
        show_hidden_dot,
    ) = {
        let s = store.read(cx);
        let pal = palette(&s.shell_settings.theme);
        let rail_pos = s.shell_settings.nav_rail_position;
        let avatar = if s.me.avatar.is_empty() {
            s.qr_avatar.clone()
        } else {
            s.me.avatar.clone()
        };
        let trash_count = s
            .hidden_msgs_cache
            .iter()
            .filter(|item| item.trashed)
            .count() as i64;
        let has_update_notice = s.update_state.has_update_notice();
        let update_ready = matches!(
            s.update_state.phase,
            crate::system::updater::UpdatePhase::ReadyToRestart { .. }
        );
        let update_version = s.update_state.available_version().map(str::to_string);
        let cloud_active = s.rail_tab == 0
            && chat_actions::resolve_cloud_id(s)
                .is_some_and(|c| s.active.as_deref() == Some(c.as_str()));
        let show_hidden_dot = s.shell_settings.effective_hidden_notify_mode()
            == crate::system::window_state::HiddenNotifyMode::SettingsDot
            && s.has_hidden_unread();
        (
            s.lang(),
            pal,
            rail_pos,
            s.my_uid.clone(),
            avatar,
            s.me.name.clone(),
            s.rail_tab,
            s.unread_total(),
            s.unread_notifications_count() as i64,
            trash_count,
            s.settings_open,
            has_update_notice,
            update_ready,
            update_version,
            cloud_active,
            show_hidden_dot,
        )
    };

    let display_name = if me_name.trim().is_empty() {
        "Zalix".to_string()
    } else {
        me_name.clone()
    };

    // Avatar chính mình 38×38: bấm mở menu Avatar (Hồ sơ cá nhân · Tài khoản · Thêm tài khoản mới).
    let st_me = store.clone();
    let me_ring = pal.specular_elevated;
    let me_tip = SharedString::from(display_name.clone());
    let is_bottom_dock = rail_pos == NavRailPosition::Bottom;
    let me_box_sz = if is_bottom_dock { 32.0 } else { 38.0 };
    let me_av_sz = if is_bottom_dock { 30.0 } else { 36.0 };
    let me_btn = div()
        .id("rail-me")
        .relative()
        .size(px(me_box_sz))
        .when(is_bottom_dock, |d| d.mr(px(4.0)))
        .when(!is_bottom_dock, |d| d.mb(px(6.0)))
        .rounded_full()
        .border_1()
        .border_color(me_ring)
        .flex()
        .items_center()
        .justify_center()
        .flex_shrink_0()
        .cursor_pointer()
        .hover(move |s| s.bg(pal.interactive_hover))
        .tooltip(move |window, cx| Tooltip::new(me_tip.clone()).build(window, cx))
        .on_click(move |_, _, cx| {
            cx.stop_propagation();
            let opened = st_me.update(cx, |s, cx| {
                // Click-outside vừa đóng popover trong cùng cú bấm: giữ đóng
                // thay vì toggle mở lại ngay (khớp `mobile_dock.rs`).
                if !s.avatar_menu_open
                    && s.avatar_menu_closed_at
                        .is_some_and(|t| t.elapsed() < std::time::Duration::from_millis(260))
                {
                    s.avatar_menu_closed_at = None;
                    cx.notify();
                    return false;
                }
                let next = !s.avatar_menu_open;
                s.close_popovers();
                s.avatar_menu_open = next;
                if next {
                    s.avatar_menu_closed_at = None;
                }
                cx.notify();
                next
            });
            if opened {
                refresh_profile_menu_items(st_me.clone(), cx);
            }
        })
        .child(render_avatar(
            store,
            &avatar,
            &display_name,
            me_av_sz,
            false,
            pal,
            cx,
        ));
    let _ = (&my_uid, &me_name);

    // Tab 0: Tin nhắn (click đúp vào icon danh sách sẽ cuộn lên đầu danh sách hội thoại)
    let st0 = store.clone();
    let tab_chat = rail_nav_btn(
        "rail-tab-chat",
        rail_tab_label(0, lang),
        IconKind::Chat,
        20.0,
        13.0,
        current_tab == 0 && !cloud_active,
        false,
        rail_pos,
        format_badge(total_unread),
        false,
        pal,
        move |_, cx| {
            static LAST_CLICK: OnceLock<Mutex<Option<Instant>>> = OnceLock::new();
            let now = Instant::now();
            let is_double = LAST_CLICK
                .get_or_init(|| Mutex::new(None))
                .lock()
                .ok()
                .map(|mut guard| {
                    let hit = guard
                        .as_ref()
                        .is_some_and(|prev| now.duration_since(*prev) <= Duration::from_millis(450));
                    if hit {
                        *guard = None;
                    } else {
                        *guard = Some(now);
                    }
                    hit
                })
                .unwrap_or(false);
            st0.update(cx, |s, cx| {
                let was_chat = s.rail_tab == 0;
                s.chat_menu = false;
                s.show_info = false;
                s.rail_tab = 0;
                if was_chat && is_double {
                    s.stranger_filter = false;
                    cx.emit(AppEvent::ScrollSidebarTop);
                }
                cx.notify();
            });
        },
    );

    // Tab 1: Bạn bè
    let st1 = store.clone();
    let tab_contacts = rail_nav_btn(
        "rail-tab-contacts",
        rail_tab_label(1, lang),
        IconKind::UserPlus,
        20.0,
        13.0,
        current_tab == 1,
        false,
        rail_pos,
        None,
        false,
        pal,
        move |_, cx| {
            st1.update(cx, |s, cx| {
                s.chat_menu = false;
                s.show_info = false;
                s.rail_tab = 1;
                cx.notify();
            });
            social_actions::load_contacts_now(st1.clone(), cx);
            social_actions::load_friend_requests_now(st1.clone(), cx);
        },
    );

    // Tab 2: Thông báo
    let st2 = store.clone();
    let tab_notifs = rail_nav_btn(
        "rail-tab-notifs",
        rail_tab_label(2, lang),
        IconKind::Bell,
        20.0,
        13.0,
        current_tab == 2,
        false,
        rail_pos,
        format_badge(unseen_notifs),
        false,
        pal,
        move |_, cx| {
            st2.update(cx, |s, cx| {
                s.chat_menu = false;
                s.show_info = false;
                s.rail_tab = 2;
                cx.notify();
            });
            social_actions::load_notifications_now(st2.clone(), cx);
        },
    );

    // Tab 4: Tin nhắn thu hồi & Thùng rác
    let st4 = store.clone();
    let tab_trash = rail_nav_btn(
        "rail-tab-trash",
        rail_tab_label(4, lang),
        IconKind::History,
        20.0,
        13.0,
        current_tab == 4,
        false,
        rail_pos,
        format_badge(trash_count),
        true,
        pal,
        move |_, cx| {
            st4.update(cx, |s, cx| {
                s.chat_menu = false;
                s.show_info = false;
                s.rail_tab = 4;
                cx.notify();
            });
            chat_actions::refresh_hidden_msgs_now(st4.clone(), cx);
        },
    );

    // Flat Cloud shortcut above Settings, same size as the nav tabs.
    let st_cloud = store.clone();
    let btn_cloud = rail_nav_btn(
        "rail-btn-my-documents",
        t(lang, "Tài liệu của tôi", "My Documents"),
        IconKind::Cloud,
        20.0,
        13.0,
        cloud_active,
        false,
        rail_pos,
        None,
        false,
        pal,
        move |_, cx| match chat_actions::resolve_cloud_id(st_cloud.read(cx)) {
            Some(cid) => {
                let locked = st_cloud.read(cx).is_thread_pin_locked(&cid);
                if !locked {
                    st_cloud.update(cx, |s, cx| {
                        s.chat_menu = false;
                        s.show_info = false;
                        s.rail_tab = 0;
                        cx.notify();
                    });
                }
                chat_actions::select_thread(st_cloud.clone(), cid, cx);
            }
            None => st_cloud.update(cx, |s, cx| {
                let lang = s.lang();
                s.show_toast(
                    t(
                        lang,
                        "Chưa tìm thấy hội thoại Cloud / My Documents",
                        "Cloud / My Documents chat not found",
                    ),
                    true,
                    cx,
                );
            }),
        },
    );

    // Dưới cùng: nút Thiết lập Zalix (42×42 bo 11px)
    // Khi có phiên bản mới: chấm accent 9px góc trên-phải với quầng sáng nhấp nháy lan tỏa
    // để nổi bật từ xa; hover hiện tooltip phiên bản mới, bấm vào nhảy thẳng tab Hệ thống.
    let st_settings = store.clone();
    let settings_tooltip: SharedString = match update_version.as_deref() {
        Some(ver) if has_update_notice => {
            if lang.is_en() {
                format!("Settings · Update v{ver} available").into()
            } else {
                format!("Thiết lập · Có bản cập nhật v{ver}").into()
            }
        }
        _ => t(lang, "Thiết lập", "Settings").into(),
    };
    let (set_bg, set_border, set_icon_color, set_hover_bg) = if settings_open {
        (
            if pal.is_dark {
                pal.interactive_active
            } else {
                pal.elevated_bg
            },
            pal.specular_elevated,
            pal.accent_fg,
            if pal.is_dark {
                pal.interactive_active
            } else {
                pal.elevated_bg
            },
        )
    } else {
        (
            gpui::transparent_black(),
            gpui::transparent_black(),
            pal.text2,
            pal.interactive_hover,
        )
    };
    let set_sz = if is_bottom_dock { 36.0 } else { 40.0 };
    let set_icon_sz = if is_bottom_dock { 18.0 } else { 20.0 };
    let mut btn_settings = div()
        .id("rail-btn-settings")
        .relative()
        .size(px(set_sz))
        .rounded(px(if is_bottom_dock { 10.0 } else { GLASS_RADII.card }))
        .bg(set_bg)
        .border_1()
        .border_color(set_border)
        .flex()
        .items_center()
        .justify_center()
        .flex_shrink_0()
        .cursor_pointer()
        .hover(move |s| s.bg(set_hover_bg))
        .tooltip(move |window, cx| Tooltip::new(settings_tooltip.clone()).build(window, cx))
        .on_click(move |_, _, cx| {
            cx.stop_propagation();
            st_settings.update(cx, |s, cx| {
                s.close_popovers();
                if s.update_state.has_update_notice() {
                    s.settings_target_tab = Some(4);
                } else {
                    s.settings_target_tab = None;
                }
                s.settings_open = true;
                cx.notify();
            });
        })
        .child(icon_state(IconKind::Settings, settings_open, set_icon_sz, set_icon_color));

    if has_update_notice {
        let dot_color = if update_ready {
            pal.green
        } else if pal.is_dark {
            pal.accent
        } else {
            hex(0x34d399)
        };
        btn_settings = btn_settings.child(
            div()
                .absolute()
                .top(px(5.0))
                .right(px(5.0))
                .size(px(9.0))
                .child(
                    div()
                        .absolute()
                        .rounded_full()
                        .bg(dot_color)
                        .with_animation(
                            ("rail-update-halo", 0u64),
                            gpui::Animation::new(Duration::from_millis(1500)).repeat(),
                            |el, d| {
                                let grow = d * 11.0;
                                el.w(px(9.0 + grow))
                                    .h(px(9.0 + grow))
                                    .left(px(-grow / 2.0))
                                    .top(px(-grow / 2.0))
                                    .opacity((1.0 - d) * 0.55)
                            },
                        ),
                )
                .child(
                    div()
                        .relative()
                        .size(px(9.0))
                        .rounded_full()
                        .bg(dot_color)
                        .border_2()
                        .border_color(pal.island_bg),
                ),
        );
    } else if show_hidden_dot {
        // Chấm nhỏ tĩnh ở góc nút Cài đặt khi hội thoại ẩn có tin mới (không số đếm, không tên).
        btn_settings = btn_settings.child(
            div()
                .absolute()
                .top(px(6.0))
                .right(px(6.0))
                .size(px(7.0))
                .rounded_full()
                .bg(pal.accent)
                .border_1()
                .border_color(pal.island_bg),
        );
    }

    let _ = rail_tab_label(current_tab, lang);

    if rail_pos == NavRailPosition::Bottom {
        return div()
            .w_full()
            .flex()
            .justify_center()
            .flex_shrink_0()
            .child(
                div()
                    .id("main-rail")
                    .h(px(BOTTOM_DOCK_HEIGHT))
                    .px(px(10.0))
                    .rounded(px(16.0))
                    .bg(pal.island_bg)
                    .border_1()
                    .border_color(pal.specular_border)
                    .shadow(pal.island_shadow())
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap(px(4.0))
                    .child(me_btn)
                    .child(tab_chat)
                    .child(tab_contacts)
                    .child(tab_notifs)
                    .child(tab_trash)
                    .child(
                        div()
                            .w(px(1.0))
                            .h(px(18.0))
                            .mx(px(4.0))
                            .rounded_full()
                            .bg(pal.line_soft),
                    )
                    .child(btn_cloud)
                    .child(btn_settings),
            )
            .into_any_element();
    }

    div()
        .id("main-rail")
        .w(px(GLASS_METRICS.rail_width))
        .h_full()
        .flex_shrink_0()
        .rounded(px(GLASS_RADII.island))
        .bg(pal.island_bg)
        .border_1()
        .border_color(pal.specular_border)
        .shadow(pal.island_shadow())
        .flex()
        .flex_col()
        .items_center()
        .py(px(10.0))
        .gap(px(6.0))
        .child(me_btn)
        .child(tab_chat)
        .child(tab_contacts)
        .child(tab_notifs)
        .child(tab_trash)
        .child(div().flex_1())
        .child(btn_cloud)
        .child(btn_settings)
        .into_any_element()
}

/// Nạp danh sách hồ sơ (`profiles.json` + trạng thái tiến trình đang mở) trên luồng nền
/// để menu Avatar hiển thị tức thì mà không chặn luồng UI GPUI.
pub fn refresh_profile_menu_items(store: Entity<AppStore>, cx: &mut App) {
    let is_en = store.read(cx).lang().is_en();
    let weak = store.downgrade();
    cx.spawn(async move |cx: &mut AsyncApp| {
        let items = spawn_bg(async move {
            tokio::task::spawn_blocking(move || profiles::snapshot_profiles(is_en))
                .await
                .unwrap_or_default()
        })
        .await
        .unwrap_or_default();
        let _ = weak.update(cx, |s, cx| {
            s.profile_menu_items = items;
            cx.notify();
        });
    })
    .detach();
}

/// Dựng mục **Tài khoản** + **Thêm tài khoản mới** gọn gàng (dùng chung cho menu Avatar
/// trên Rail desktop và Mobile Dock; tuân thủ giới hạn cứng tối đa 3 hồ sơ).
pub fn render_accounts_menu_section(
    store: &Entity<AppStore>,
    id_prefix: &'static str,
    lang: Lang,
    pal: Palette,
    pop_hover: Hsla,
    on_close: Rc<dyn Fn(&mut App)>,
    cx: &mut App,
) -> AnyElement {
    let (mut items, current_name, current_uid, current_unread, pending_delete) = {
        let s = store.read(cx);
        let name = if s.me.name.trim().is_empty() {
            t(lang, "Tài khoản chính", "Main account").to_string()
        } else {
            s.me.name.clone()
        };
        (
            s.profile_menu_items.clone(),
            name,
            s.my_uid.clone(),
            s.unread_total(),
            s.profile_delete_confirm.clone(),
        )
    };
    if items.is_empty() {
        items.push(ProfileMenuItem {
            id: profiles::active_profile_id().to_string(),
            name: current_name,
            uid: current_uid,
            is_default: profiles::is_default_profile(),
            is_current: true,
            is_running: true,
            unread: current_unread,
        });
    }

    let count = items.len();
    let can_add = count < MAX_PROFILES;

    let mut sec = div()
        .w_full()
        .mt(px(4.0))
        .pt(px(6.0))
        .border_t_1()
        .border_color(pal.line_soft)
        .flex()
        .flex_col()
        .gap(px(2.0))
        .child(
            div()
                .px(px(9.0))
                .pb(px(3.0))
                .flex()
                .items_center()
                .justify_between()
                .child(
                    div()
                        .text_size(px(11.0))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(pal.muted)
                        .child(t(lang, "Tài khoản", "Accounts")),
                )
                .child(
                    div()
                        .text_size(px(10.5))
                        .text_color(pal.muted)
                        .child(format!("{count}/{MAX_PROFILES}")),
                ),
        );

    for (idx, item) in items.iter().enumerate() {
        let is_current = item.is_current;
        let is_running = item.is_running;
        let unread = item.unread;
        let can_remove = !item.is_default && !is_current && !is_running;
        let confirming_remove =
            can_remove && pending_delete.as_deref() == Some(item.id.as_str());
        let dot_color = if is_running {
            pal.green
        } else {
            hexa(if pal.is_dark { 0x9aa4b2 } else { 0x64748b }, 0.45)
        };
        let target_id = item.id.clone();
        let target_name = item.name.clone();
        let st_switch = store.clone();
        let close_switch = on_close.clone();

        let mut row = div()
            .id(ElementId::Name(SharedString::from(format!(
                "{id_prefix}-acct-{idx}"
            ))))
            .w_full()
            .px(px(9.0))
            .py(px(6.5))
            .rounded(px(9.0))
            .flex()
            .items_center()
            .justify_between()
            .gap(px(6.0))
            .when(!is_current, |d| {
                d.cursor_pointer()
                    .hover(move |s| s.bg(pop_hover))
                    .on_click(move |_, _, cx| {
                        cx.stop_propagation();
                        close_switch(cx);
                        let id_bg = target_id.clone();
                        let name_bg = target_name.clone();
                        let st_bg = st_switch.clone();
                        cx.spawn(async move |cx: &mut AsyncApp| {
                            let res = spawn_bg(async move {
                                tokio::task::spawn_blocking(move || {
                                    profiles::activate_or_launch_profile(&id_bg)
                                })
                                .await
                                .map_err(|e| e.to_string())?
                            })
                            .await
                            .unwrap_or_else(|e| Err(e.to_string()));
                            cx.update(|cx| {
                                match res {
                                    Ok(false) => {
                                        st_bg.update(cx, |s, cx| {
                                            let msg = if s.lang().is_en() {
                                                format!("Opening {name_bg}…")
                                            } else {
                                                format!("Đang mở cửa sổ {name_bg}…")
                                            };
                                            s.show_toast(msg, false, cx);
                                        });
                                    }
                                    Err(err) => {
                                        st_bg.update(cx, |s, cx| {
                                            s.show_toast(err, true, cx);
                                        });
                                    }
                                    Ok(true) => {}
                                }
                            });
                        })
                        .detach();
                    })
            })
            .child(
                div()
                    .flex_1()
                    .min_w(px(0.0))
                    .flex()
                    .items_center()
                    .gap(px(7.5))
                    .child(
                        div()
                            .size(px(6.5))
                            .rounded_full()
                            .bg(dot_color)
                            .flex_shrink_0(),
                    )
                    .child(
                        div()
                            .flex_1()
                            .min_w(px(0.0))
                            .text_size(px(12.5))
                            .font_weight(if is_current {
                                FontWeight::SEMIBOLD
                            } else {
                                FontWeight::MEDIUM
                            })
                            .text_color(if is_current { pal.text } else { pal.text2 })
                            .truncate()
                            .child(SharedString::from(item.name.clone())),
                    ),
            );

        if is_current {
            row = row.child(icon(IconKind::Check, 13.0, pal.accent_fg));
        } else if is_running {
            let stop_id = item.id.clone();
            let stop_name = item.name.clone();
            let st_stop = store.clone();
            let mut right_actions = div()
                .flex()
                .items_center()
                .gap(px(5.0))
                .flex_shrink_0();
            if unread > 0 {
                right_actions = right_actions.child(
                    count_badge(badge_label(unread), pal.badge, hex(0xffffff), false)
                        .h(px(16.0))
                        .min_w(px(16.0))
                        .text_size(px(9.5)),
                );
            }
            right_actions = right_actions.child(
                div()
                    .id(ElementId::Name(SharedString::from(format!(
                        "{id_prefix}-acct-stop-{idx}"
                    ))))
                    .size(px(22.0))
                    .rounded(px(6.0))
                    .flex()
                    .items_center()
                    .justify_center()
                    .flex_shrink_0()
                    .cursor_pointer()
                    .hover(move |s| s.bg(hexa(0xf05d67, if pal.is_dark { 0.20 } else { 0.13 })))
                    .tooltip(move |w, cx| {
                        Tooltip::new(t(
                            lang,
                            "Tắt tiến trình tài khoản này",
                            "Quit this account process",
                        ))
                        .build(w, cx)
                    })
                    .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                    .on_click(move |_, _, cx| {
                        cx.stop_propagation();
                        let id_bg = stop_id.clone();
                        let name_bg = stop_name.clone();
                        let st_bg = st_stop.clone();
                        cx.spawn(async move |cx: &mut AsyncApp| {
                            let res = spawn_bg(async move {
                                tokio::task::spawn_blocking(move || {
                                    profiles::stop_running_profile(&id_bg)
                                })
                                .await
                                .map_err(|e| e.to_string())?
                            })
                            .await
                            .unwrap_or_else(|e| Err(e.to_string()));
                            cx.update(|cx| match res {
                                Ok(()) => {
                                    refresh_profile_menu_items(st_bg.clone(), cx);
                                    st_bg.update(cx, |s, cx| {
                                        let msg = if s.lang().is_en() {
                                            format!("Closed {name_bg}")
                                        } else {
                                            format!("Đã tắt tiến trình {name_bg}")
                                        };
                                        s.show_toast(msg, false, cx);
                                    });
                                }
                                Err(err) => {
                                    refresh_profile_menu_items(st_bg.clone(), cx);
                                    st_bg.update(cx, |s, cx| {
                                        s.show_toast(err, true, cx);
                                    });
                                }
                            });
                        })
                        .detach();
                    })
                    .child(icon(IconKind::Power, 13.0, pal.danger)),
            );
            row = row.child(right_actions);
        } else if can_remove {
            let rm_id = item.id.clone();
            let st_rm = store.clone();
            row = row.child(
                div()
                    .id(ElementId::Name(SharedString::from(format!(
                        "{id_prefix}-acct-rm-{idx}"
                    ))))
                    .px(px(if confirming_remove { 6.0 } else { 4.0 }))
                    .py(px(2.0))
                    .rounded(px(6.0))
                    .flex_shrink_0()
                    .cursor_pointer()
                    .when(confirming_remove, |d| {
                        d.bg(hexa(0xf05d67, if pal.is_dark { 0.22 } else { 0.14 }))
                            .text_size(px(10.5))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(pal.danger)
                            .child(t(lang, "Xoá?", "Remove?"))
                    })
                    .when(!confirming_remove, |d| {
                        d.hover(move |s| s.bg(hexa(0xf05d67, 0.14)))
                            .tooltip(move |w, cx| {
                                Tooltip::new(t(lang, "Xoá hồ sơ", "Remove profile")).build(w, cx)
                            })
                            .child(icon(IconKind::Trash, 12.0, pal.muted))
                    })
                    .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                    .on_click(move |_, _, cx| {
                        cx.stop_propagation();
                        if !confirming_remove {
                            st_rm.update(cx, |s, cx| {
                                s.profile_delete_confirm = Some(rm_id.clone());
                                cx.notify();
                            });
                            return;
                        }
                        let id_bg = rm_id.clone();
                        let st_bg = st_rm.clone();
                        st_rm.update(cx, |s, cx| {
                            s.profile_delete_confirm = None;
                            cx.notify();
                        });
                        cx.spawn(async move |cx: &mut AsyncApp| {
                            let res = spawn_bg(async move {
                                tokio::task::spawn_blocking(move || {
                                    profiles::remove_secondary_profile(&id_bg)
                                })
                                .await
                                .map_err(|e| e.to_string())?
                            })
                            .await
                            .unwrap_or_else(|e| Err(e.to_string()));
                            cx.update(|cx| match res {
                                Ok(()) => {
                                    refresh_profile_menu_items(st_bg.clone(), cx);
                                    st_bg.update(cx, |s, cx| {
                                        let msg = t(
                                            s.lang(),
                                            "Đã xoá hồ sơ phụ",
                                            "Removed secondary profile",
                                        );
                                        s.show_toast(msg, false, cx);
                                    });
                                }
                                Err(err) => {
                                    st_bg.update(cx, |s, cx| {
                                        s.show_toast(err, true, cx);
                                    });
                                }
                            });
                        })
                        .detach();
                    }),
            );
        }

        sec = sec.child(row);
    }

    if can_add {
        let st_add = store.clone();
        let close_add = on_close;
        sec = sec.child(
            div()
                .id(ElementId::Name(SharedString::from(format!(
                    "{id_prefix}-add-account"
                ))))
                .w_full()
                .mt(px(2.0))
                .px(px(9.0))
                .py(px(7.0))
                .rounded(px(9.0))
                .flex()
                .items_center()
                .gap(px(8.0))
                .cursor_pointer()
                .hover(move |s| s.bg(pop_hover))
                .on_click(move |_, _, cx| {
                    cx.stop_propagation();
                    close_add(cx);
                    let st_bg = st_add.clone();
                    cx.spawn(async move |cx: &mut AsyncApp| {
                        let res = spawn_bg(async move {
                            tokio::task::spawn_blocking(profiles::create_and_launch_new_profile)
                                .await
                                .map_err(|e| e.to_string())?
                        })
                        .await
                        .unwrap_or_else(|e| Err(e.to_string()));
                        cx.update(|cx| match res {
                            Ok(_) => {
                                refresh_profile_menu_items(st_bg.clone(), cx);
                                st_bg.update(cx, |s, cx| {
                                    let msg = t(
                                        s.lang(),
                                        "Đã mở cửa sổ đăng nhập tài khoản mới",
                                        "Opened a new account sign-in window",
                                    );
                                    s.show_toast(msg, false, cx);
                                });
                            }
                            Err(err) => {
                                st_bg.update(cx, |s, cx| {
                                    s.show_toast(err, true, cx);
                                });
                            }
                        });
                    })
                    .detach();
                })
                .child(icon(IconKind::Plus, 14.0, pal.accent_fg))
                .child(
                    div()
                        .text_size(px(12.5))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(pal.accent_fg)
                        .child(t(lang, "Thêm tài khoản mới", "Add new account")),
                ),
        );
    } else {
        sec = sec.child(
            div()
                .w_full()
                .mt(px(2.0))
                .px(px(9.0))
                .py(px(5.0))
                .text_size(px(11.0))
                .text_color(pal.muted)
                .child(t(
                    lang,
                    "Đã đạt tối đa 3 tài khoản",
                    "Maximum of 3 accounts reached",
                )),
        );
    }

    sec.into_any_element()
}

/// Popover menu Avatar trên Rail desktop (nổi ở tầng overlay gốc của `RootShell`).
pub fn render_avatar_menu_popover(
    store: &Entity<AppStore>,
    top_offset: f32,
    outer_pad: f32,
    cx: &mut App,
) -> Option<AnyElement> {
    let (open, lang, pal, rail_pos, my_uid, me_name, avatar) = {
        let s = store.read(cx);
        if !s.avatar_menu_open || !s.logged_in {
            return None;
        }
        let avatar = if s.me.avatar.is_empty() {
            s.qr_avatar.clone()
        } else {
            s.me.avatar.clone()
        };
        (
            s.avatar_menu_open,
            s.lang(),
            palette(&s.shell_settings.theme),
            s.shell_settings.nav_rail_position,
            s.my_uid.clone(),
            s.me.name.clone(),
            avatar,
        )
    };
    if !open {
        return None;
    }

    let display_name = if me_name.trim().is_empty() {
        "Zalix".to_string()
    } else {
        me_name.clone()
    };

    let pop_bg = pal.elevated_bg;
    let pop_border = pal.specular_elevated;
    let pop_hover = pal.interactive_hover;

    let st_out = store.clone();
    let st_close_rc = store.clone();
    let on_close: Rc<dyn Fn(&mut App)> = Rc::new(move |cx: &mut App| {
        st_close_rc.update(cx, |s, cx| {
            s.avatar_menu_open = false;
            s.profile_delete_confirm = None;
            cx.notify();
        });
    });

    let st_profile = store.clone();
    let uid_p = my_uid;
    let name_p = me_name;
    let av_p = avatar;
    let st_logout = store.clone();

    let accounts_sec = render_accounts_menu_section(
        store,
        "rail-av",
        lang,
        pal,
        pop_hover,
        on_close,
        cx,
    );

    let card = div()
        .id("rail-avatar-popover")
        .w(px(236.0))
        .p(px(6.0))
        .rounded(px(GLASS_RADII.popover))
        .bg(pop_bg)
        .border_1()
        .border_color(pop_border)
        .shadow(pal.elevated_shadow())
        .occlude()
        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
        .on_mouse_down_out(move |_, _, cx| {
            st_out.update(cx, |s, cx| {
                s.avatar_menu_open = false;
                s.avatar_menu_closed_at = Some(std::time::Instant::now());
                s.profile_delete_confirm = None;
                cx.notify();
            });
        })
        .flex()
        .flex_col()
        .child(
            div()
                .px(px(9.0))
                .pt(px(6.0))
                .pb(px(8.0))
                .mb(px(4.0))
                .border_b_1()
                .border_color(pal.line_soft)
                .flex()
                .flex_col()
                .gap(px(1.5))
                .child(
                    div()
                        .text_size(px(13.0))
                        .font_weight(FontWeight::BOLD)
                        .text_color(pal.text)
                        .truncate()
                        .child(display_name),
                )
                .child(
                    div()
                        .text_size(px(11.0))
                        .text_color(pal.green)
                        .child(t(lang, "Đang hoạt động", "Online")),
                ),
        )
        .child(
            div()
                .id("rail-av-profile")
                .w_full()
                .px(px(9.0))
                .py(px(7.5))
                .rounded(px(GLASS_RADII.menu_item))
                .flex()
                .items_center()
                .gap(px(9.0))
                .cursor_pointer()
                .hover(move |s| s.bg(pop_hover))
                .on_click(move |_, _, cx| {
                    cx.stop_propagation();
                    st_profile.update(cx, |s, cx| {
                        s.avatar_menu_open = false;
                        s.profile_delete_confirm = None;
                        cx.notify();
                    });
                    social_actions::open_person_card(
                        st_profile.clone(),
                        api::GroupMember {
                            uid: uid_p.clone(),
                            name: name_p.clone(),
                            avatar: av_p.clone(),
                            ..Default::default()
                        },
                        cx,
                    );
                })
                .child(icon(IconKind::Users, 15.0, pal.accent_fg))
                .child(
                    div()
                        .text_size(px(12.5))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(pal.text)
                        .child(t(lang, "Thông tin cá nhân", "My profile")),
                ),
        )
        .child(accounts_sec)
        .child(
            div()
                .w_full()
                .mt(px(4.0))
                .pt(px(4.0))
                .border_t_1()
                .border_color(pal.line_soft)
                .flex()
                .flex_col()
                .gap(px(2.0))
                .child(
                    div()
                        .id("rail-av-logout")
                        .w_full()
                        .px(px(9.0))
                        .py(px(7.5))
                        .rounded(px(GLASS_RADII.menu_item))
                        .flex()
                        .items_center()
                        .gap(px(9.0))
                        .cursor_pointer()
                        .hover(move |s| s.bg(hexa(0xf05d67, 0.14)))
                        .on_click(move |_, _, cx| {
                            cx.stop_propagation();
                            st_logout.update(cx, |s, cx| {
                                s.close_popovers();
                                s.logout_confirm = true;
                                cx.notify();
                            });
                        })
                        .child(icon(IconKind::Logout, 15.0, pal.danger))
                        .child(
                            div()
                                .text_size(px(12.5))
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(pal.danger)
                                .child(t(lang, "Đăng xuất", "Log out")),
                        ),
                ),
        );

    match rail_pos {
        NavRailPosition::Left => Some(
            card.absolute()
                .left(px(
                    outer_pad + GLASS_METRICS.rail_width + GLASS_METRICS.island_gap,
                ))
                .top(px(top_offset + outer_pad))
                .into_any_element(),
        ),
        NavRailPosition::Right => Some(
            card.absolute()
                .right(px(
                    outer_pad + GLASS_METRICS.rail_width + GLASS_METRICS.island_gap,
                ))
                .top(px(top_offset + outer_pad))
                .into_any_element(),
        ),
        NavRailPosition::Bottom => Some(
            div()
                .absolute()
                .left_0()
                .right_0()
                .bottom(px(6.0 + BOTTOM_DOCK_HEIGHT + 6.0))
                .flex()
                .justify_center()
                .child(card)
                .into_any_element(),
        ),
    }
}
