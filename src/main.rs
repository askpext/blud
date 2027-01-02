#![windows_subsystem = "windows"]
mod catalog;
#[cfg(windows)]
#[path = "windows.rs"]
mod platform;
#[cfg(target_os = "macos")]
#[path = "macos.rs"]
mod platform;
#[cfg(target_os = "linux")]
#[path = "linux.rs"]
mod platform;
mod protocol;
mod radio;
mod report;
#[cfg(windows)]
mod tray;
use gpui::{prelude::*, *};
use gpui_platform::application;
use protocol::{Change, Model};
use radio::{Request, View};
use std::{
    sync::{Arc, mpsc::Sender},
    time::Duration,
};
const PAPER: u32 = 0xf5ebcd;
const INK: u32 = 0x0c3142;
const FOAM: u32 = 0xfff4cf;
const MINT: u32 = 0x88d4d5;
const TILE: u32 = 0x19495b;

struct Blud {
    lake: Arc<Image>,
    view: View,
    tx: Sender<Request>,
    busy: bool,
    menu: bool,
    report: Option<report::Report>,
    catalog: bool,
    eq_open: bool,
}

fn row() -> Div {
    div().flex().items_center()
}
fn label(s: impl Into<SharedString>, n: f32, c: u32) -> Div {
    div().text_size(px(n)).text_color(rgb(c)).child(s.into())
}
fn number(value: Option<u8>) -> Div {
    let digits = [
        [14, 17, 19, 21, 25, 17, 14],
        [4, 12, 4, 4, 4, 4, 14],
        [14, 17, 1, 2, 4, 8, 31],
        [30, 1, 1, 14, 1, 1, 30],
        [2, 6, 10, 18, 31, 2, 2],
        [31, 16, 16, 30, 1, 1, 30],
        [14, 16, 16, 30, 17, 17, 14],
        [31, 1, 2, 4, 8, 8, 8],
        [14, 17, 17, 14, 17, 17, 14],
        [14, 17, 17, 15, 1, 1, 14],
        [0, 0, 0, 31, 0, 0, 0],
        [17, 18, 2, 4, 8, 9, 17],
    ];
    let mut glyphs: Vec<usize> = value
        .map(|v| v.to_string().bytes().map(|b| (b - 48) as usize).collect())
        .unwrap_or(vec![10, 10]);
    glyphs.push(11);
    let mut result = row().gap(px(5.)).items_start();
    for i in glyphs {
        let s = if i == 11 { 3. } else { 6. };
        let mut glyph = div().relative().w(px(5. * s)).h(px(7. * s + 3.));
        for (offset, color) in [(3., INK), (0., FOAM)] {
            for (y, bits) in digits[i].iter().enumerate() {
                for x in 0..5 {
                    if bits & (16 >> x) != 0 {
                        glyph = glyph.child(
                            div()
                                .absolute()
                                .top(px(y as f32 * s + offset))
                                .left(px(x as f32 * s + offset))
                                .size(px(s))
                                .bg(rgb(color)),
                        )
                    }
                }
            }
        }
        result = result.child(glyph);
    }
    result
}
impl Blud {
    fn new(cx: &mut Context<Self>) -> Self {
        let (tx, rx) = radio::start();
        cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor()
                    .timer(Duration::from_millis(200))
                    .await;
                if let Some(v) = rx.try_iter().last() {
                    if this
                        .update(cx, |s, cx| {
                            if s.view.active != v.active || v.state.eq.is_none() {
                                s.eq_open = false;
                            }
                            s.view = v;
                            s.busy = false;
                            cx.notify()
                        })
                        .is_err()
                    {
                        break;
                    }
                } else if this.upgrade().is_none() {
                    break;
                }
            }
        })
        .detach();
        Self {
            lake: Arc::new(Image::from_bytes(
                ImageFormat::Png,
                include_bytes!("../assets/lake.png").to_vec(),
            )),
            view: View {
                message: "Looking for earbuds…".into(),
                ..Default::default()
            },
            tx,
            busy: false,
            menu: false,
            report: None,
            catalog: false,
            eq_open: false,
        }
    }
    fn send(&mut self, req: Request, cx: &mut Context<Self>) {
        if !self.busy && self.tx.send(req).is_ok() {
            self.busy = true;
            self.eq_open = false;
            self.menu = false;
            cx.notify()
        }
    }
    fn change(&mut self, c: Change, cx: &mut Context<Self>) {
        if let Some(d) = &self.view.active {
            self.send(Request::Set(d.addr, c), cx)
        }
    }
}
impl Render for Blud {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let v = &self.view;
        let state = &v.state;
        let title = v
            .active
            .as_ref()
            .map(|d| d.name.clone())
            .unwrap_or("Your earbuds".into());
        let status = if self.busy { "Syncing…" } else { &v.message };
        let main = state.battery[..2]
            .iter()
            .flatten()
            .min()
            .copied()
            .or(v.level);
        let basic = v.active.as_ref().and_then(|d| {
            if let Model::Basic(brand) = d.model {
                Some(brand)
            } else {
                None
            }
        });
        let mut logo = row().gap(px(3.));
        for h in [8., 16., 23., 12., 18., 8.] {
            logo = logo.child(div().w(px(3.)).h(px(h)).bg(rgb(INK)))
        }
        let top = row()
            .justify_between()
            .w_full()
            .h(px(48.))
            .px(px(4.))
            .child(
                row()
                    .flex_1()
                    .gap_2()
                    .child(logo)
                    .child(label("blud", 23., INK).font_weight(FontWeight::BOLD))
                    .on_mouse_down(MouseButton::Left, |_, w, _| w.start_window_move()),
            )
            .child(
                row()
                    .gap_2()
                    .child(
                        label("Not connecting?", 13., 0x176382)
                            .id("help")
                            .px_1()
                            .py_1()
                            .rounded_md()
                            .hover(|s| s.bg(rgb(0xe2d7b6)))
                            .cursor_pointer()
                            .on_click(cx.listener(|s, _, _, cx| {
                                s.eq_open = false;
                                s.menu = false;
                                s.report = Some(report::Report::new(&s.view));
                                cx.notify()
                            })),
                    )
                    .child(
                        label("Devices", 14., INK)
                            .id("devices")
                            .px_2()
                            .py_1()
                            .rounded_md()
                            .cursor_pointer()
                            .hover(|s| s.bg(rgb(0xe2d7b6)))
                            .on_click(cx.listener(|s, _, _, cx| {
                                s.menu = !s.menu;
                                s.catalog = false;
                                s.eq_open = false;
                                cx.notify()
                            })),
                    )
                    .child(
                        label("↻", 21., INK)
                            .id("refresh")
                            .px_2()
                            .cursor_pointer()
                            .on_click(cx.listener(|s, _, _, cx| s.send(Request::Refresh, cx))),
                    )
                    .child(
                        label("−", 20., INK)
                            .id("min")
                            .px_2()
                            .cursor_pointer()
                            .on_click(|_, w, _| w.minimize_window()),
                    )
                    .child(
                        label("×", 21., INK)
                            .id("quit")
                            .px_2()
                            .cursor_pointer()
                            .on_click(|_, w, _| w.remove_window()),
                    ),
            );
        let hero = div()
            .relative()
            .w_full()
            .h(px(300.))
            .flex_none()
            .child(img(self.lake.clone()).w_full().h_full().rounded(px(22.)))
            .child(
                div()
                    .absolute()
                    .left(px(20.))
                    .top(px(20.))
                    .child(
                        label(title, 20., FOAM)
                            .font_weight(FontWeight::SEMIBOLD)
                            .w(px(238.))
                            .truncate(),
                    )
                    .child(label(status.to_owned(), 13., 0xffffff).max_w(px(236.))),
            )
            .child(
                div()
                    .absolute()
                    .right(px(21.))
                    .top(px(22.))
                    .child(number(main)),
            );
        let mut cells = row().w_full().justify_between().px(px(24.)).h(px(56.));
        for (i, name) in ["Left", "Right", "Case"].iter().enumerate() {
            let value = state.battery[i]
                .map(|x| format!("{}{}%", if state.charging[i] { "+" } else { "" }, x))
                .unwrap_or("—".into());
            let mut bars = row().gap(px(2.));
            for j in 0..5 {
                bars = bars.child(
                    div()
                        .bg(rgb(if state.battery[i].unwrap_or(0) > j * 20 {
                            MINT
                        } else {
                            0x34596a
                        }))
                        .w(px(4.))
                        .h(px(11.)),
                )
            }
            cells = cells.child(
                row()
                    .gap_2()
                    .child(bars)
                    .child(label(*name, 13., MINT))
                    .child(label(value, 14., FOAM).font_weight(FontWeight::SEMIBOLD)),
            );
        }
        let mut modes = row().gap_1().p(px(4.)).bg(rgb(TILE)).rounded_lg().w_full();
        for (i, name) in ["Off", "ANC", "Ambient"].iter().enumerate() {
            let i = i as u8;
            let active = state.noise == Some(i);
            modes = modes.child(
                row()
                    .flex_1()
                    .justify_center()
                    .h(px(34.))
                    .rounded_md()
                    .bg(rgb(if active { FOAM } else { TILE }))
                    .child(label(*name, 14., if active { INK } else { FOAM }))
                    .id(("mode", i as usize))
                    .when(state.noise.is_some(), |el| {
                        el.cursor_pointer().on_click(
                            cx.listener(move |s, _, _, cx| s.change(Change::Noise(i), cx)),
                        )
                    })
                    .when(state.noise.is_none(), |el| el.opacity(0.48)),
            );
        }
        let presets = ["Nature Balance", "Bass Boost", "Clear Vocals", "Clear Bass"];
        let editable = v
            .active
            .as_ref()
            .is_some_and(|d| matches!(d.model, Model::Realme | Model::RealmeT310))
            && state.eq.is_some();
        let eq = match state.eq {
            Some(id) if editable => format!(
                "{}  ›",
                presets.get(id as usize).copied().unwrap_or("Other preset")
            ),
            Some(id) => format!("Mode {id}"),
            None => "—".to_string(),
        };
        let eqrow = row()
            .w_full()
            .h(px(49.))
            .justify_between()
            .child(label("Equalizer", 15., FOAM))
            .child(label(eq, 15., MINT))
            .id("eq")
            .when(editable, |el| {
                el.cursor_pointer().on_click(cx.listener(|s, _, _, cx| {
                    s.eq_open = !s.eq_open;
                    s.menu = false;
                    cx.notify()
                }))
            });
        let spatial_toggle =
            row()
                .w(px(45.))
                .h(px(24.))
                .p(px(3.))
                .rounded_full()
                .bg(rgb(if state.spatial == Some(true) {
                    MINT
                } else {
                    TILE
                }))
                .when(state.spatial == Some(true), |el| el.justify_end())
                .child(div().size(px(18.)).rounded_full().bg(rgb(
                    if state.spatial == Some(true) {
                        INK
                    } else {
                        PAPER
                    },
                )));
        let spatial_row = row()
            .w_full()
            .h(px(47.))
            .justify_between()
            .border_t_1()
            .border_color(rgb(TILE))
            .child(label("Spatial audio", 15., FOAM))
            .child(
                row()
                    .gap_2()
                    .child(label(
                        match state.spatial {
                            Some(true) => "On",
                            Some(false) => "Off",
                            None => "—",
                        },
                        14.,
                        MINT,
                    ))
                    .child(spatial_toggle),
            )
            .id("spatial")
            .when_some(state.spatial, |el, b| {
                el.cursor_pointer()
                    .on_click(cx.listener(move |s, _, _, cx| s.change(Change::Spatial(!b), cx)))
            });
        let spatial_supported = v
            .active
            .as_ref()
            .is_some_and(|d| d.model == Model::RealmeT310);
        let toggle = row()
            .w(px(45.))
            .h(px(24.))
            .p(px(3.))
            .rounded_full()
            .bg(rgb(if state.dual == Some(true) { MINT } else { TILE }))
            .when(state.dual == Some(true), |el| el.justify_end())
            .child(
                div()
                    .size(px(18.))
                    .rounded_full()
                    .bg(rgb(if state.dual == Some(true) { INK } else { PAPER })),
            );
        let dual = row()
            .w_full()
            .h(px(47.))
            .justify_between()
            .border_t_1()
            .border_color(rgb(TILE))
            .child(label("Dual connection", 15., FOAM))
            .child(
                row()
                    .gap_2()
                    .child(label(
                        match state.dual {
                            Some(true) => "On",
                            Some(false) => "Off",
                            None => "—",
                        },
                        14.,
                        MINT,
                    ))
                    .child(toggle),
            )
            .id("dual")
            .when_some(state.dual, |el, b| {
                el.cursor_pointer()
                    .on_click(cx.listener(move |s, _, _, cx| s.change(Change::Dual(!b), cx)))
            });
        let panel = div()
            .px(px(22.))
            .child(label("Noise control", 15., FOAM).mb_2())
            .child(modes)
            .child(eqrow)
            .when(spatial_supported, |el| el.child(spatial_row))
            .child(dual);
        let panel = if v
            .active
            .as_ref()
            .is_some_and(|d| matches!(d.model, Model::RealmePreview(_)))
        {
            let mode = match state.noise {
                Some(0) => "Off",
                Some(1) => "ANC",
                Some(2) => "Ambient",
                _ => "Unavailable",
            };
            let line = |key: &'static str, value: String| {
                row()
                    .justify_between()
                    .child(label(key, 15., MINT))
                    .child(label(value, 15., FOAM))
            };
            div()
                .px(px(22.))
                .child(label("Read-only preview", 16., FOAM).mb_2())
                .child(line("Noise control", mode.into()))
                .child(line(
                    "Product ID",
                    state
                        .product
                        .clone()
                        .unwrap_or_else(|| "Unavailable".into()),
                ))
                .child(line(
                    "Firmware",
                    state
                        .firmware
                        .clone()
                        .unwrap_or_else(|| "Unavailable".into()),
                ))
        } else {
            panel
        };
        let mut shell = div()
            .relative()
            .size_full()
            .font_family(if cfg!(windows) {
                "Segoe UI"
            } else if cfg!(target_os = "macos") {
                "Helvetica Neue"
            } else {
                "DejaVu Sans"
            })
            .bg(rgb(PAPER))
            .px(px(16.))
            .pb(px(16.))
            .child(top)
            .child(
                div()
                    .rounded(px(22.))
                    .overflow_hidden()
                    .bg(rgb(INK))
                    .w_full()
                    .h(px(596.))
                    .child(hero)
                    .when(basic.is_none(),|el|el.child(cells).child(panel))
                    .when_some(basic,|el,brand|{
                        let text=if !v.active.as_ref().is_some_and(|d|d.connected){"Connect your earbuds to check battery."}
                        else if v.level.is_some(){"Battery reported by the computer."}else{"No battery level reported by the computer."};
                        el.child(div().px(px(24.)).pt_3()
                         .child(row().justify_between().child(label(brand,18.,FOAM).font_weight(FontWeight::SEMIBOLD)).child(label("Basic support",14.,MINT)))
                         .child(label(text,14.,FOAM).mt_2())
                         .child(label("Noise control, EQ and dual connection still need a model adapter.",14.,MINT).mt_1())
                         .child(row().mt_5().gap_2()
                             .child(label("Sound settings  ↗",14.,INK).px_3().py_2().rounded_md().bg(rgb(FOAM)).id("sound").cursor_pointer().on_click(|_,_,_|platform::sound_settings()))
                             .child(label("Bluetooth  ↗",14.,FOAM).px_3().py_2().rounded_md().bg(rgb(TILE)).id("pair").cursor_pointer().on_click(|_,_,_|platform::settings()))))
                    }),
            );
        if self.menu {
            let mut menu = div()
                .absolute()
                .top(px(48.))
                .right(px(16.))
                .bg(rgb(FOAM))
                .p_2()
                .rounded_lg()
                .shadow_lg();
            if self.catalog {
                menu = menu
                    .w(px(380.))
                    .p_4()
                    .child(
                        label("‹  Back to devices", 15., INK)
                            .mb_3()
                            .id("back")
                            .cursor_pointer()
                            .on_click(cx.listener(|s, _, _, cx| {
                                s.catalog = false;
                                cx.notify()
                            })),
                    )
                    .child(label("Device controls", 16., INK).font_weight(FontWeight::SEMIBOLD))
                    .child(label("Read only · realme Buds N1 and Air 7", 14., INK).mb_3())
                    .child(
                        label(
                            format!("Basic support · {} brands", catalog::BRANDS.len()),
                            16.,
                            INK,
                        )
                        .font_weight(FontWeight::SEMIBOLD),
                    )
                    .child(
                        label(
                            "Recognized names show pairing status and battery when available.",
                            14.,
                            INK,
                        )
                        .mb_2(),
                    )
                    .child(label(
                        catalog::BRANDS
                            .iter()
                            .map(|(name, _)| *name)
                            .collect::<Vec<_>>()
                            .join("  ·  "),
                        14.,
                        INK,
                    ));
            } else {
                let mut list = div().id("paired-list").max_h(px(340.)).overflow_y_scroll();
                for (i, d) in v.devices.iter().enumerate() {
                    let addr = d.addr;
                    list = list.child(
                        label(
                            format!(
                                "{}   ·   {}",
                                d.name,
                                if d.connected { "Connected" } else { "Paired" }
                            ),
                            15.,
                            INK,
                        )
                        .p_2()
                        .id(("device", i))
                        .cursor_pointer()
                        .hover(|s| s.bg(rgb(MINT)))
                        .on_click(
                            cx.listener(move |s, _, _, cx| s.send(Request::Select(addr), cx)),
                        ),
                    );
                }
                menu = menu
                    .w(px(338.))
                    .child(list)
                    .child(
                        label("Supported devices  ›", 14., 0x176382)
                            .p_2()
                            .id("catalog")
                            .cursor_pointer()
                            .on_click(cx.listener(|s, _, _, cx| {
                                s.catalog = true;
                                cx.notify()
                            })),
                    )
                    .child(
                        label("Open Bluetooth settings  ↗", 14., 0x176382)
                            .p_2()
                            .id("settings")
                            .cursor_pointer()
                            .on_click(cx.listener(|s, _, _, cx| {
                                platform::settings();
                                s.menu = false;
                                cx.notify()
                            })),
                    );
            }
            shell = shell.child(menu);
        }
        if self.eq_open && editable {
            let mut menu = div()
                .absolute()
                .bottom(px(102.))
                .right(px(34.))
                .bg(rgb(FOAM))
                .p_2()
                .rounded_lg()
                .shadow_lg();
            for (i, p) in presets.iter().enumerate() {
                menu = menu.child(
                    label(*p, 15., INK)
                        .p_2()
                        .w(px(150.))
                        .id(("preset", i))
                        .cursor_pointer()
                        .hover(|s| s.bg(rgb(MINT)))
                        .on_click(
                            cx.listener(move |s, _, _, cx| s.change(Change::Eq(i as u8), cx)),
                        ),
                )
            }
            shell = shell.child(menu)
        }
        if let Some(r) = &self.report {
            let mut card = div()
                .absolute()
                .inset_0()
                .bg(rgb(PAPER))
                .p(px(24.))
                .occlude()
                .child(
                    row()
                        .justify_between()
                        .child(label("Not connecting?", 23., INK).font_weight(FontWeight::BOLD))
                        .child(
                            label("×", 24., INK)
                                .px_2()
                                .id("dismiss")
                                .cursor_pointer()
                                .on_click(cx.listener(|s, _, _, cx| {
                                    s.report = None;
                                    cx.notify()
                                })),
                        ),
                )
                .child(label("Review the details for your public GitHub issue.", 14., INK).mb_3());
            let mut fields = div().bg(rgb(INK)).rounded_lg().p_3();
            for (k, val) in [
                ("Brand", r.brand),
                ("Model", r.name()),
                ("Product ID", &r.product),
                ("Hardware", &r.ids),
                ("Firmware", &r.firmware),
                ("Connection", &r.status),
                ("Support", r.support),
                ("System", &r.system),
            ] {
                fields = fields.child(
                    row()
                        .justify_between()
                        .h(px(27.))
                        .child(label(k, 13., MINT))
                        .child(label(val.to_owned(), 13., FOAM).max_w(px(272.)).truncate()),
                );
            }
            card = card.child(fields);
            if let Some(alias) = &r.alias {
                card = card.child(
                    label(
                        format!(
                            "{} Include Bluetooth name: {}",
                            if r.share_alias { "☑" } else { "☐" },
                            alias
                        ),
                        14.,
                        INK,
                    )
                    .py_2()
                    .id("alias")
                    .cursor_pointer()
                    .on_click(cx.listener(|s, _, _, cx| {
                        if let Some(r) = s.report.as_mut() {
                            r.share_alias = !r.share_alias
                        }
                        cx.notify()
                    })),
                );
            }
            if r.support != "Undetected" {
                card = card.child(
                    label("My earbuds aren't listed  ›", 14., 0x176382)
                        .py_1()
                        .id("missing")
                        .cursor_pointer()
                        .on_click(cx.listener(|s, _, _, cx| {
                            s.report = Some(report::Report::new(&View::default()));
                            cx.notify()
                        })),
                );
            }
            card=card.child(label("We aim to list your model within 12 hours. Full controls may take more testing.",15.,INK).mt_2().font_weight(FontWeight::SEMIBOLD))
                .child(label("GitHub opens with the details filled in. Add anything missing, then select Create issue to publish.",14.,INK).mt_2())
                .child(row().mt_3().gap_2()
                    .child(label("Open GitHub issue  ↗",15.,FOAM).bg(rgb(INK)).px_3().py_2().rounded_md().id("issue").cursor_pointer().on_click(cx.listener(|s,_,_,cx|{
                        if let Some(r)=&s.report{cx.open_url(&r.url())}
                    })))
                    .child(label("Back",15.,INK).px_3().py_2().id("back-help").cursor_pointer().on_click(cx.listener(|s,_,_,cx|{s.report=None;cx.notify()}))));
            shell = shell.child(card);
        }
        shell
    }
}
fn main() {
    #[cfg(windows)]
    let _tray = tray::Tray::new();
    application().run(|cx: &mut App| {
        let bounds = Bounds::centered(None, size(px(464.), px(660.)), cx);
        cx.open_window(
            WindowOptions {
                app_id: Some("io.askpext.blud".into()),
                icon: Some(Arc::new(
                    image::load_from_memory(include_bytes!("../assets/blud.png"))
                        .unwrap()
                        .into_rgba8(),
                )),
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                is_resizable: false,
                titlebar: Some(TitlebarOptions {
                    title: Some("blud".into()),
                    appears_transparent: true,
                    ..Default::default()
                }),
                ..Default::default()
            },
            |_, cx| cx.new(Blud::new),
        )
        .detach_and_log_err(cx);
        cx.on_window_closed(|cx, _| {
            if cx.windows().is_empty() {
                cx.quit()
            }
        })
        .detach();
        cx.activate(true);
    });
}
