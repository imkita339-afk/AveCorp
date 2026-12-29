#![windows_subsystem = "windows"]
mod deck;
mod game;
mod goods;
mod hands;
mod network;
mod price;
mod projector;
mod state;
mod tunnel;
mod update;

use serde::Deserialize;
use serde_json::{Value, json};
use state::{Portrait, Session, catalog};
use std::{
    borrow::Cow,
    collections::BTreeMap,
    env, fs,
    path::{Path, PathBuf},
    sync::atomic::{AtomicBool, Ordering},
    sync::{Arc, RwLock},
    thread,
};
use tao::{
    dpi::LogicalSize,
    event::{Event, WindowEvent},
    event_loop::{ControlFlow, EventLoopBuilder},
    platform::windows::{IconExtWindows, WindowBuilderExtWindows},
    window::{Fullscreen, Icon, Theme, WindowBuilder},
};
use wry::{NewWindowResponse, WebContext, WebViewBuilder, http::Response};

type Gallery = Arc<RwLock<Vec<Portrait>>>;
type Reply = Result<Value, String>;

#[derive(Deserialize, Debug)]
#[serde(tag = "cmd", rename_all = "camelCase")]
enum Command {
    Init,
    Projector {
        enabled: bool,
    },
    StageFull,
    Present {
        data: Value,
    },
    Room {
        context: hands::Context,
    },
    Collect {
        close: bool,
    },
    ChooseLot {
        index: usize,
    },
    Roster {
        names: Vec<String>,
    },
    AddGuest {
        name: String,
    },
    Toggle {
        name: String,
    },
    Draw {
        count: usize,
        volunteers: Vec<String>,
    },
    Undo,
    Clear,
    Award {
        names: Vec<String>,
        delta: i32,
    },
    Reset,
    Open {
        scene: String,
    },
    Step {
        index: usize,
    },
    Topic {
        theme: usize,
        length: usize,
        mix: bool,
    },
    Bids {
        index: usize,
        values: BTreeMap<String, Value>,
        reveal: bool,
    },
    NextLot {
        index: usize,
    },
    SkipLot {
        index: usize,
    },
    Source {
        index: usize,
    },
    Fx,
    Answers {
        values: Vec<String>,
    },
    Folder {
        default: bool,
    },
    Full,
    Minimize,
    Check,
    Install,
    Networks,
    CancelPhone,
    Phone {
        enabled: bool,
        ip: Option<std::net::Ipv4Addr>,
        #[serde(default)]
        online: bool,
    },
}
#[derive(Deserialize, Debug)]
struct Request {
    id: u64,
    #[serde(flatten)]
    command: Command,
}
enum Msg {
    Action(Request),
    Finish(u64, Reply, bool),
    Started(u64, Box<Result<hands::Hands, String>>),
}

struct App {
    root: PathBuf,
    bundled: PathBuf,
    gallery: Gallery,
    session: Session,
}
impl App {
    fn new(root: PathBuf, bundled: PathBuf) -> Self {
        let mut session = Session::load(&root);
        let photos = catalog(session.folder.as_ref().unwrap_or(&bundled));
        if session.photo >= photos.len() {
            session.photo = 0;
        }
        Self {
            root,
            bundled,
            session,
            gallery: Arc::new(RwLock::new(photos)),
        }
    }
    fn view(&self) -> Value {
        let mut data = serde_json::to_value(&self.session).unwrap();
        data["topics"] = json!(&*deck::TOPICS);
        data["products"] = json!(&*price::PRODUCTS);
        let photos = self.gallery.read().unwrap();
        data["photos"] = json!(*photos);
        data["version"] = json!(env!("CARGO_PKG_VERSION"));
        data
    }
    fn act(&mut self, command: Command) -> Reply {
        use Command::*;
        let mut next = self.session.clone();
        let mut replacement = None;
        match command {
            Init => return Ok(self.view()),
            AddGuest { name } => next.game.add(&name)?,
            Roster { names } => {
                next.game.set_roster(names)?;
                next.sync_bids();
            }
            Toggle { name } => {
                next.game.toggle(&name)?;
                next.sync_bids();
            }
            Draw { count, volunteers } => {
                if count != if next.scene == "pitch" { 4 } else { 1 } {
                    return Err("Проверьте размер команды.".into());
                }
                next.game.draw(count, volunteers)?;
            }
            Undo => next.game.undo_draw()?,
            Clear => next.game.clear_selection(),
            Award { names, delta } => {
                for n in names {
                    next.game.award(&n, delta)?
                }
            }
            Reset => next.restart(),
            Open { scene } => {
                if !Session::valid_scene(&scene) {
                    return Err("Неизвестный экран.".into());
                }
                if scene != next.scene {
                    let carry = next.scene == "home" && scene == "photo";
                    if !carry {
                        next.game.clear_selection();
                    }
                    next.scene = scene;
                    next.slide = 0;
                }
            }
            Step { index } => match next.scene.as_str() {
                "photo" if index < self.gallery.read().unwrap().len() => {
                    next.photo = index;
                    next.game.clear_selection()
                }
                "pitch" if index <= next.deck.len() + 1 => next.slide = index,
                _ => return Err("Такого раунда нет.".into()),
            },
            Topic { theme, length, mix } => next.new_round(theme, length, mix)?,
            Bids {
                index,
                values,
                reveal,
            } => next.submit_bids(index, values, reveal)?,
            ChooseLot { index } => {
                if next.scene != "price" || index >= price::PRODUCTS.len() || index == next.lot {
                    return Err("Выберите другой товар.".into());
                }
                next.clear_lot(index);
            }
            NextLot { index } => next.advance_lot(index, false)?,
            SkipLot { index } => next.advance_lot(index, true)?,
            Source { index } => {
                self.session.open_source(index)?;
                return Ok(self.view());
            }
            Fx => next.fx = !next.fx,
            Answers { values } => {
                let gallery = self.gallery.read().unwrap();
                if values.len() != gallery.len() {
                    return Err("Список фотографий изменился.".into());
                }
                for (p, s) in gallery.iter().zip(values) {
                    if s.chars().count() > 160 {
                        return Err("Сократите ответ до 160 знаков.".into());
                    }
                    next.answers.insert(p.key.clone(), s.trim().into());
                }
            }
            Folder { default } => {
                let dir = if default {
                    self.bundled.clone()
                } else {
                    let Some(dir) = rfd::FileDialog::new()
                        .set_title("Папка с портретами")
                        .pick_folder()
                    else {
                        return Ok(self.view());
                    };
                    dir
                };
                let files = catalog(&dir);
                if files.is_empty() && !default {
                    return Err("В этой папке нет изображений PNG, JPEG или WebP до 32 МБ.".into());
                }
                next.folder = if default { None } else { Some(dir) };
                next.photo = 0;
                if next.scene == "photo" {
                    next.game.clear_selection()
                }
                replacement = Some(files);
            }
            _ => return Err("Команда недоступна.".into()),
        }
        next.save(&self.root)?;
        self.session = next;
        if let Some(list) = replacement {
            *self.gallery.write().unwrap() = list;
        }
        Ok(self.view())
    }
}

fn asset(path: &str, gallery: &Gallery) -> Response<Cow<'static, [u8]>> {
    macro_rules! embed {
        ($f:literal) => {
            Cow::Borrowed(include_bytes!(concat!("../ui/", $f)).as_slice())
        };
    }
    let bytes: Cow<'static, [u8]> = match path {
        "/" | "/index.html" => embed!("index.html"),
        "/stage.html" => embed!("stage.html"),
        "/stage.js" => embed!("stage.js"),
        "/stage.css" => embed!("stage.css"),
        "/show.js" => embed!("show.js"),
        "/show.css" => embed!("show.css"),
        "/app.js" => embed!("app.js"),
        "/deck.js" => embed!("deck.js"),
        "/deck.css" => embed!("deck.css"),
        "/morph.js" => embed!("morph.js"),
        "/extras.js" => embed!("extras.js"),
        "/extras.css" => embed!("extras.css"),
        "/style.css" => embed!("style.css"),
        "/icon.ico" => embed!("icon.ico"),
        "/art/party.webp" => embed!("art/party.webp"),
        "/art/penguin.webp" => embed!("art/penguin.webp"),
        "/art/wc.webp" => embed!("art/wc.webp"),
        "/art/fryer.webp" => embed!("art/fryer.webp"),
        "/art/alt1.webp" => embed!("art/alt1.webp"),
        "/art/alt3.webp" => embed!("art/alt3.webp"),
        "/art/alt4.webp" => embed!("art/alt4.webp"),
        "/art/mad1.webp" => embed!("art/mad1.webp"),
        "/art/mad2.webp" => embed!("art/mad2.webp"),
        "/art/mad3.webp" => embed!("art/mad3.webp"),
        "/art/mad4.webp" => embed!("art/mad4.webp"),
        "/art/mad5.webp" => embed!("art/mad5.webp"),
        "/art/moods1.webp" => embed!("art/moods1.webp"),
        "/art/moods2.webp" => embed!("art/moods2.webp"),
        "/art/goods1.webp" => embed!("art/goods1.webp"),
        "/art/goods2.webp" => embed!("art/goods2.webp"),
        "/art/goods3.webp" => embed!("art/goods3.webp"),
        "/art/mic.webp" => embed!("art/mic.webp"),
        "/fonts/manrope-cyrillic.woff2" => embed!("fonts/manrope-cyrillic.woff2"),
        "/fonts/manrope-latin.woff2" => embed!("fonts/manrope-latin.woff2"),
        "/fonts/unbounded-cyrillic.woff2" => embed!("fonts/unbounded-cyrillic.woff2"),
        "/fonts/unbounded-latin.woff2" => embed!("fonts/unbounded-latin.woff2"),
        other => {
            if let Some(id) = other
                .strip_prefix("/products/")
                .and_then(|f| f.strip_suffix(".webp"))
                .and_then(|s| s.parse::<usize>().ok())
                && let Some(data) = goods::FILES.get(id)
            {
                return Response::builder()
                    .header("Content-Type", "image/webp")
                    .header("Cache-Control", "private, max-age=3600")
                    .body(Cow::Borrowed(*data))
                    .unwrap();
            }
            let pics = gallery.read().unwrap();
            let pic = other
                .strip_prefix("/portrait/")
                .and_then(|k| pics.iter().find(|p| p.key == k));
            if let Some(p) = pic
                && let Ok(data) = fs::read(&p.path)
            {
                let mime = if data.starts_with(b"\x89PNG") {
                    "image/png"
                } else if data.starts_with(b"RIFF") {
                    "image/webp"
                } else {
                    "image/jpeg"
                };
                return Response::builder()
                    .header("Content-Type", mime)
                    .header("Cache-Control", "no-store")
                    .body(Cow::Owned(data))
                    .unwrap();
            }
            return Response::builder()
                .status(404)
                .body(Cow::Borrowed(&[][..]))
                .unwrap();
        }
    };
    let mime = match Path::new(path).extension().and_then(|x| x.to_str()) {
        Some("webp") => "image/webp",
        Some("woff2") => "font/woff2",
        Some("js") => "text/javascript; charset=utf-8",
        Some("css") => "text/css; charset=utf-8",
        Some("ico") => "image/x-icon",
        _ => "text/html; charset=utf-8",
    };
    Response::builder().header("Content-Type",mime).header("Cache-Control","no-store")
        .header("Content-Security-Policy","default-src 'self'; style-src 'self' 'unsafe-inline'; object-src 'none'; base-uri 'none'; frame-src 'none'; form-action 'none'; connect-src 'none'")
        .body(bytes).unwrap()
}

fn run() -> Result<(), Box<dyn std::error::Error>> {
    let root = PathBuf::from(env::var_os("LOCALAPPDATA").ok_or("LOCALAPPDATA")?).join("AveCorp");
    fs::create_dir_all(&root)?;
    let bundled = env::current_exe()?.parent().unwrap().join("portraits");
    let mut app = App::new(root.clone(), bundled);
    let events = EventLoopBuilder::<Msg>::with_user_event().build();
    let proxy = events.create_proxy();
    let icon = Icon::from_resource(1, None).ok();
    let window = WindowBuilder::new()
        .with_title("AveCorp")
        .with_theme(Some(Theme::Dark))
        .with_taskbar_icon(icon.clone())
        .with_window_icon(icon)
        .with_inner_size(LogicalSize::new(1320., 816.))
        .with_min_inner_size(LogicalSize::new(860., 560.))
        .with_maximized(true)
        .build(&events)?;
    let mut ctx = WebContext::new(Some(root.join("WebView")));
    let gallery = app.gallery.clone();
    let ipc = proxy.clone();
    let web = WebViewBuilder::new_with_web_context(&mut ctx)
        .with_background_color((17, 11, 27, 255))
        .with_custom_protocol("ave".into(), move |_, req| {
            asset(req.uri().path(), &gallery)
        })
        .with_ipc_handler(move |req| {
            if let Ok(r) = serde_json::from_str(req.body()) {
                let _ = ipc.send_event(Msg::Action(r));
            }
        })
        .with_navigation_handler(|s| {
            matches!(
                s.as_str(),
                "http://ave.localhost/" | "ave://localhost/" | "https://ave.localhost/"
            )
        })
        .with_new_window_req_handler(|_, _| NewWindowResponse::Deny)
        .with_devtools(false)
        .with_url("ave://localhost/")
        .build(&window)?;
    let mut hands: Option<hands::Hands> = None;
    let mut connecting: Option<(u64, Arc<AtomicBool>)> = None;
    let mut screen: Option<projector::Projector> = None;
    let mut updating = false;
    events.run(move |event, target, control| {
        *control = ControlFlow::Wait;
        let send = |id: u64, result: Reply| {
            let v = match result {
                Ok(value) => json!({"value":value}),
                Err(error) => json!({"error":error}),
            };
            let _ = web.evaluate_script(&format!("window.receive({id},{v})"));
        };
        match event {
            Event::WindowEvent {
                event: WindowEvent::CloseRequested,
                window_id,
                ..
            } if window_id == window.id() => {
                if let Some((_,flag))=&connecting {flag.store(true,Ordering::Release);}
                if let Some(h)=&hands { let _=h.commit_arrivals(&mut app.session,&app.root); }
                hands=None;
                *control=ControlFlow::Exit;
            },
            Event::WindowEvent {
                event: WindowEvent::CloseRequested,
                window_id,
                ..
            } if screen.as_ref().is_some_and(|p| p.id() == window_id) => {
                screen = None;
                let _ = web.evaluate_script("window.stageClosed?.()");
            }
            Event::UserEvent(Msg::Action(Request { id, command })) => {
                let out = match command {
                    Command::Full => {
                        let full = window.fullscreen().is_none();
                        window.set_fullscreen(full.then_some(Fullscreen::Borderless(None)));
                        Ok(json!(full))
                    }
                    Command::Minimize => {
                        window.set_minimized(true);
                        Ok(Value::Null)
                    }
                    Command::Check | Command::Install if !updating => {
                        updating = true;
                        let install = matches!(command, Command::Install);
                        let proxy = proxy.clone();
                        thread::spawn(move || {
                            let res = if install {
                                update::install().map(|_| Value::Null)
                            } else {
                                update::check().map(|v| json!(v))
                            };
                            let _ = proxy.send_event(Msg::Finish(id, res, install));
                        });
                        return;
                    }
                    Command::Check | Command::Install => Err("Проверка уже идёт.".into()),
                    Command::Projector { enabled } => {
                        if !enabled {
                            screen = None;
                            Ok(json!(false))
                        } else if screen.is_some() {
                            Ok(json!(true))
                        } else {
                            projector::Projector::open(
                                target,
                                &window,
                                &mut ctx,
                                app.gallery.clone(),
                            )
                            .map(|p| {
                                screen = Some(p);
                                json!(true)
                            })
                        }
                    }
                    Command::StageFull => {
                        if let Some(p) = &screen {
                            p.toggle_fullscreen()
                        }
                        Ok(Value::Null)
                    }
                    Command::Present { data } => {
                        if let Some(p) = &screen {
                            p.present(&data)
                        }
                        Ok(Value::Null)
                    }
                    Command::Room { context } => {
                        if let Some(h) = &hands {
                            h.update(context)
                        }
                        Ok(Value::Null)
                    }
                    Command::Collect { close } => match &hands {
                        None=>Ok(Value::Null),
                        Some(h)=>h.collect(close, &mut app.session, &app.root),
                    },
                    Command::Networks=>Ok(json!(network::list())),
                    Command::CancelPhone=>{
                        if let Some((old,flag))=connecting.take(){
                            flag.store(true,Ordering::Release);
                            send(old,Err("Подключение отменено.".into()));
                        }
                        Ok(Value::Null)
                    },
                    Command::Phone { enabled, ip, online } => {
                        if !enabled {
                            if let Some(h)=&hands && let Err(msg)=h.commit_arrivals(&mut app.session,&app.root){
                                send(id,Err(msg));
                                return;
                            }
                            hands = None;
                            Ok(json!(app.session.game))
                        } else if connecting.is_some() || hands.is_some() {
                            Err("Сначала отключите текущий приём ответов.".into())
                        } else {
                            let flag=Arc::new(AtomicBool::new(false));
                            connecting=Some((id,flag.clone()));
                            let proxy=proxy.clone();
                            let root=app.root.clone();
                            thread::spawn(move || {
                                let result=hands::Hands::start(ip,online,&root,&flag);
                                let _=proxy.send_event(Msg::Started(id,Box::new(result)));
                            });
                            return;
                        }
                    }
                    cmd => {
                        let roster = matches!(
                            cmd,
                            Command::Roster { .. } | Command::AddGuest { .. } | Command::Toggle { .. } | Command::Reset
                        );
                        let r = app.act(cmd);
                        if roster && let Some(h) = &hands {
                            h.roster(&app.session.game);
                        }
                        r
                    }
                };
                send(id, out);
            }
            Event::UserEvent(Msg::Started(id,result))=>{
                if connecting.as_ref().is_some_and(|(active,_)|*active==id) {
                    connecting=None;
                    send(id,result.map(|h|{
                        h.roster(&app.session.game);
                        let info=json!({"url":h.url,"qr":h.qr,"network":h.network,"online":h.network.is_none(),"joined":0});
                        hands=Some(h);
                        info
                    }));
                }
            }
            Event::UserEvent(Msg::Finish(id, result, install)) => {
                updating = false;
                if install && result.is_ok() {
                    hands=None;
                    *control = ControlFlow::Exit;
                }
                send(id, result);
            }
            _ => (),
        }
    })
}
fn main() {
    if let Err(e) = run() {
        rfd::MessageDialog::new()
            .set_title("AveCorp")
            .set_level(rfd::MessageLevel::Error)
            .set_description(format!(
                "Не удалось открыть приложение. Проверьте Microsoft Edge WebView2.\n{e}"
            ))
            .show();
    }
}
