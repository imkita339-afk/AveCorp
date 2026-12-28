//! Экран зала получает только подготовленный ведущим кадр. Команды здесь не принимаются.
use crate::{Gallery, Msg, asset};
use serde_json::Value;
use std::{
    cell::{Cell, OnceCell, RefCell},
    rc::Rc,
};
use tao::{
    dpi::{LogicalSize, PhysicalPosition, PhysicalSize},
    event_loop::EventLoopWindowTarget,
    platform::windows::{IconExtWindows, WindowBuilderExtWindows},
    window::{Fullscreen, Icon, Theme, Window, WindowBuilder, WindowId},
};
use wry::{
    NewWindowResponse, PageLoadEvent, WebContext, WebView, WebViewBuilder, WebViewBuilderExtWindows,
};

const STAGE: &str = "ave://localhost/stage.html";
const BACKGROUND: (u8, u8, u8, u8) = (17, 11, 27, 255);

fn stage_url(url: &str) -> bool {
    matches!(
        url,
        STAGE | "http://ave.localhost/stage.html" | "https://ave.localhost/stage.html"
    )
}

#[derive(Default)]
struct Stage {
    web: OnceCell<WebView>,
    loaded: Cell<bool>,
    latest: RefCell<Option<String>>,
}

impl Stage {
    fn flush(&self) {
        if self.loaded.get()
            && let Some(web) = self.web.get()
            && let Some(script) = self.latest.borrow().as_ref()
        {
            let _ = web.evaluate_script(script);
        }
    }
}

pub struct Projector {
    // Уничтожаем WebView до его родительского окна.
    stage: Rc<Stage>,
    window: Window,
}

impl Projector {
    pub fn open(
        target: &EventLoopWindowTarget<Msg>,
        main: &Window,
        context: &mut WebContext,
        gallery: Gallery,
    ) -> Result<Self, String> {
        let host = main.current_monitor().or_else(|| main.primary_monitor());
        let second = host.as_ref().and_then(|current| {
            main.available_monitors()
                .find(|monitor| monitor != current && monitor.position() != current.position())
        });
        let icon = Icon::from_resource(1, None).ok();
        let mut builder = WindowBuilder::new()
            .with_title("AveCorp · Экран зала")
            .with_theme(Some(Theme::Dark))
            .with_window_icon(icon.clone())
            .with_taskbar_icon(icon)
            .with_background_color(BACKGROUND)
            .with_visible(false)
            .with_focused(false)
            .with_inner_size(LogicalSize::new(960., 540.));
        if let Some(monitor) = second.as_ref().or(host.as_ref()) {
            // Сохраняем удобный размер и на случай выхода из полноэкранного режима.
            let size = monitor.size();
            let origin = monitor.position();
            let width = (size.width as f64 * 0.75)
                .min(size.height as f64 * 0.75 * 16. / 9.)
                .min(960. * monitor.scale_factor()) as u32;
            let height = width * 9 / 16;
            builder = builder
                .with_inner_size(PhysicalSize::new(width, height))
                .with_position(PhysicalPosition::new(
                    origin.x + ((size.width - width) / 2) as i32,
                    origin.y + ((size.height - height) / 2) as i32,
                ));
        }
        let window = builder
            .build(target)
            .map_err(|e| format!("Не удалось создать окно для зала. {e}"))?;

        let stage = Rc::new(Stage::default());
        // Слабая ссылка позволяет закрыть окно даже в середине загрузки.
        let output = Rc::downgrade(&stage);
        let web = WebViewBuilder::new_with_web_context(context)
            .with_background_color(BACKGROUND)
            .with_focused(false)
            .with_custom_protocol("ave".into(), move |_, req| {
                asset(req.uri().path(), &gallery)
            })
            .with_navigation_handler(|url| stage_url(&url))
            .with_new_window_req_handler(|_, _| NewWindowResponse::Deny)
            .with_download_started_handler(|_, _| false)
            .with_drag_drop_handler(|_| true)
            .with_default_context_menus(false)
            .with_browser_accelerator_keys(false)
            .with_devtools(false)
            .with_on_page_load_handler(move |event, url| {
                if let Some(stage) = output.upgrade() {
                    match event {
                        PageLoadEvent::Started => stage.loaded.set(false),
                        PageLoadEvent::Finished
                            if stage_url(&url) && !stage.loaded.replace(true) =>
                        {
                            stage.flush();
                        }
                        _ => {}
                    }
                }
            })
            .with_url(STAGE)
            .build(&window)
            .map_err(|e| format!("Не удалось загрузить экран зала. {e}"))?;
        let _ = stage.web.set(web);
        window.set_visible(true);
        if let Some(monitor) = second {
            window.set_fullscreen(Some(Fullscreen::Borderless(Some(monitor))));
            main.set_focus();
        }
        Ok(Self { stage, window })
    }

    pub fn id(&self) -> WindowId {
        self.window.id()
    }

    pub fn present(&self, data: &Value) {
        // JSON.parse сохраняет обычные свойства даже для имён вроде "__proto__".
        // До завершения загрузки запоминается только самый свежий кадр.
        let encoded = Value::String(data.to_string());
        self.stage
            .latest
            .replace(Some(format!("window.present(JSON.parse({encoded}))")));
        self.stage.flush();
    }

    pub fn toggle_fullscreen(&self) {
        let enter = self.window.fullscreen().is_none();
        self.window
            .set_fullscreen(enter.then_some(Fullscreen::Borderless(None)));
    }
}
