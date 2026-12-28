#![windows_subsystem = "windows"]
mod game;
mod hands;
mod state;
mod update;

use serde::Deserialize;
use serde_json::{Value, json};
use state::{Portrait, Session, catalog};
use std::{
    borrow::Cow,
    env, fs,
    path::{Path, PathBuf},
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
    Roster {
        names: Vec<String>,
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
        alternate: bool,
    },
    Fx,
    Questions {
        items: Option<Vec<[String; 2]>>,
    },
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
    Phone {
        enabled: bool,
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
    Raised(String),
    Finish(u64, Reply, bool),
}

struct App {
    root: PathBuf,
    bundled: PathBuf,
    gallery: Gallery,
    session: Session,
    quiz: Vec<[String; 2]>,
}
impl App {
    fn new(root: PathBuf, bundled: PathBuf) -> Self {
        let mut session = Session::load(&root);
        if session.theme >= 5 || session.slide > 5 {
            session.theme = 0;
            session.slide = 0;
        }
        if session.questions.as_ref().is_some_and(|q| q.is_empty()) {
            session.questions = None;
        }
        let quiz: Vec<[String; 2]> = serde_json::from_str(include_str!("../ui/quiz.json")).unwrap();
        let photos = catalog(session.folder.as_ref().unwrap_or(&bundled));
        if session.photo >= photos.len() {
            session.photo = 0;
        }
        if session.quiz >= session.questions.as_ref().unwrap_or(&quiz).len() {
            session.quiz = 0;
        }
        Self {
            root,
            bundled,
            session,
            gallery: Arc::new(RwLock::new(photos)),
            quiz,
        }
    }
    fn view(&self) -> Value {
        let mut data = serde_json::to_value(&self.session).unwrap();
        if self.session.questions.is_none() {
            data["questions"] = json!(self.quiz);
        }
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
            Roster { names } => next.game.set_roster(names)?,
            Toggle { name } => next.game.toggle(&name)?,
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
                if !matches!(
                    scene.as_str(),
                    "home" | "quiz" | "photo" | "pitch" | "scores" | "pause"
                ) {
                    return Err("Неизвестный экран.".into());
                }
                if scene != next.scene {
                    let carry = next.scene == "home" && matches!(scene.as_str(), "quiz" | "photo");
                    if !carry {
                        next.game.clear_selection();
                    }
                    next.scene = scene;
                    next.slide = 0;
                }
            }
            Step { index } => match next.scene.as_str() {
                "quiz" if index < next.questions.as_ref().unwrap_or(&self.quiz).len() => {
                    next.quiz = index;
                    next.game.clear_selection()
                }
                "photo" if index < self.gallery.read().unwrap().len() => {
                    next.photo = index;
                    next.game.clear_selection()
                }
                "pitch" if index <= 5 => next.slide = index,
                _ => return Err("Такого раунда нет.".into()),
            },
            Topic { theme, alternate } if theme < 5 => {
                next.theme = theme;
                next.alternate = alternate;
                next.slide = 0;
            }
            Fx => next.fx = !next.fx,
            Questions { items } => {
                if let Some(ref a) = items
                    && (a.is_empty()
                        || a.len() > 300
                        || a.iter()
                            .flatten()
                            .any(|t| t.trim().is_empty() || t.chars().count() > 250))
                {
                    return Err(
                        "Нужно от 1 до 300 пар. Заполните каждый вопрос и ответ, до 250 знаков."
                            .into(),
                    );
                }
                next.questions = items;
                next.quiz = 0;
                if next.scene == "quiz" {
                    next.game.clear_selection()
                }
            }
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
        "/app.js" => embed!("app.js"),
        "/style.css" => embed!("style.css"),
        "/icon.ico" => embed!("icon.ico"),
        "/art/party.webp" => embed!("art/party.webp"),
        "/art/penguin.webp" => embed!("art/penguin.webp"),
        "/art/wc.webp" => embed!("art/wc.webp"),
        "/art/fryer.webp" => embed!("art/fryer.webp"),
        "/art/alt1.webp" => embed!("art/alt1.webp"),
        "/art/alt3.webp" => embed!("art/alt3.webp"),
        "/art/alt4.webp" => embed!("art/alt4.webp"),
        "/fonts/manrope-cyrillic.woff2" => embed!("fonts/manrope-cyrillic.woff2"),
        "/fonts/manrope-latin.woff2" => embed!("fonts/manrope-latin.woff2"),
        "/fonts/unbounded-cyrillic.woff2" => embed!("fonts/unbounded-cyrillic.woff2"),
        "/fonts/unbounded-latin.woff2" => embed!("fonts/unbounded-latin.woff2"),
        other => {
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
    let mut hands = None;
    let active_names = Arc::new(RwLock::new(Vec::<String>::new()));
    let refresh_names = |app: &App, names: &RwLock<Vec<String>>| {
        *names.write().unwrap() = app
            .session
            .game
            .players
            .iter()
            .filter(|p| p.active)
            .map(|p| p.name.to_lowercase())
            .collect();
    };
    refresh_names(&app, &active_names);
    let mut updating = false;
    events.run(move |event, _, control| {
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
                ..
            } => *control = ControlFlow::Exit,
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
                    Command::Phone { enabled } => {
                        if enabled {
                            let proxy = proxy.clone();
                            let active_names = active_names.clone();
                            hands::Hands::start(move |s| {
                                active_names.read().unwrap().contains(&s.to_lowercase())
                                    && proxy.send_event(Msg::Raised(s)).is_ok()
                            })
                            .map(|h| {
                                let v = json!({"url":h.url,"qr":h.qr});
                                hands = Some(h);
                                v
                            })
                        } else {
                            hands = None;
                            Ok(Value::Null)
                        }
                    }
                    cmd => {
                        let r = app.act(cmd);
                        refresh_names(&app, &active_names);
                        r
                    }
                };
                send(id, out);
            }
            Event::UserEvent(Msg::Raised(name)) if hands.is_some() => {
                let _ = web.evaluate_script(&format!("window.raised({})", json!(name)));
            }
            Event::UserEvent(Msg::Finish(id, result, install)) => {
                updating = false;
                if install && result.is_ok() {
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
