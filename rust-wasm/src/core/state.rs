use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Route {
    Room {
        slug: Option<String>,
    },
    Desktop {
        open: Option<(AppId, Option<String>)>,
        skip_boot: bool,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TimeOfDay {
    Day,
    Sunset,
    Night,
}

impl TimeOfDay {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Day => "day",
            Self::Sunset => "sunset",
            Self::Night => "night",
        }
    }

    pub fn from_str_name(s: &str) -> Self {
        match s {
            "sunset" => Self::Sunset,
            "night" => Self::Night,
            _ => Self::Day,
        }
    }

    pub fn css_class(self) -> &'static str {
        match self {
            Self::Day => "xp-wallpaper tod-day",
            Self::Sunset => "xp-wallpaper tod-sunset",
            Self::Night => "xp-wallpaper tod-night",
        }
    }

    pub fn cycle(self) -> Self {
        match self {
            Self::Day => Self::Sunset,
            Self::Sunset => Self::Night,
            Self::Night => Self::Day,
        }
    }

    pub fn icon(self) -> &'static str {
        match self {
            Self::Day => "☀️",
            Self::Sunset => "🌇",
            Self::Night => "🌙",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScreenMode {
    Boot,
    Login,
    Desktop,
    Off,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum AppId {
    Welcome,
    About,
    Resume,
    Projects,
    Browser,
    Media,
    Contact,
    Music,
    Notepad,
    Recycle,
    Paint,
    Guestbook,
    Games,
    Mines,
    Solitaire,
    Snake,
    Reversi,
    Typer,
    Inbox,
    Pinball,
    Run,
    Settings,
}

impl AppId {
    pub fn title(self) -> &'static str {
        match self {
            Self::Welcome => "Welcome to Khush XP",
            Self::About => "About Me",
            Self::Resume => "My Resume",
            Self::Projects => "My Projects",
            Self::Browser => "Khush Explorer",
            Self::Media => "Media Player",
            Self::Contact => "Contact Me",
            Self::Music => "My Music",
            Self::Notepad => "Notepad",
            Self::Recycle => "Recycle Bin",
            Self::Paint => "Paint",
            Self::Guestbook => "Guestbook",
            Self::Games => "Games",
            Self::Mines => "Mines",
            Self::Solitaire => "Solitaire",
            Self::Snake => "Grass Snake",
            Self::Reversi => "Reversi",
            Self::Typer => "Headline Rush",
            Self::Inbox => "Inbox Zero",
            Self::Pinball => "Pinball: Press Run",
            Self::Run => "Run",
            Self::Settings => "Display Properties",
        }
    }

    pub fn icon(self) -> &'static str {
        match self {
            Self::Welcome => "🪟",
            Self::About => "🧑‍💻",
            Self::Resume => "📄",
            Self::Projects => "📁",
            Self::Browser => "🌐",
            Self::Media => "🎬",
            Self::Contact => "✉️",
            Self::Music => "💿",
            Self::Notepad => "📝",
            Self::Recycle => "🗑️",
            Self::Paint => "🎨",
            Self::Guestbook => "📖",
            Self::Games => "🕹️",
            Self::Mines => "💣",
            Self::Solitaire => "🃏",
            Self::Snake => "🐍",
            Self::Reversi => "⚫",
            Self::Typer => "⌨️",
            Self::Inbox => "📥",
            Self::Pinball => "🎱",
            Self::Run => "▶️",
            Self::Settings => "🖥️",
        }
    }

    pub fn default_size(self) -> (f64, f64) {
        match self {
            Self::Welcome => (470.0, 225.0),
            Self::Run => (390.0, 190.0),
            Self::Settings => (390.0, 290.0),
            Self::About => (620.0, 460.0),
            Self::Resume => (700.0, 520.0),
            Self::Projects => (760.0, 490.0),
            Self::Browser => (820.0, 540.0),
            Self::Media => (680.0, 480.0),
            Self::Contact => (540.0, 430.0),
            Self::Music => (520.0, 460.0),
            Self::Notepad => (540.0, 400.0),
            Self::Recycle => (520.0, 360.0),
            Self::Paint => (640.0, 480.0),
            Self::Guestbook => (500.0, 440.0),
            Self::Games => (540.0, 350.0),
            Self::Mines => (310.0, 360.0),
            Self::Solitaire => (560.0, 480.0),
            Self::Snake => (420.0, 470.0),
            Self::Reversi => (390.0, 440.0),
            Self::Typer => (520.0, 360.0),
            Self::Inbox => (460.0, 480.0),
            Self::Pinball => (420.0, 540.0),
        }
    }

    pub fn from_str_id(s: &str) -> Option<Self> {
        match s {
            "welcome" => Some(Self::Welcome),
            "about" | "me" | "khush" => Some(Self::About),
            "resume" | "cv" => Some(Self::Resume),
            "projects" | "work" | "portfolio" => Some(Self::Projects),
            "browser" | "explorer" => Some(Self::Browser),
            "media" | "video" => Some(Self::Media),
            "contact" | "mail" | "email" => Some(Self::Contact),
            "music" | "spotify" => Some(Self::Music),
            "notepad" | "notes" => Some(Self::Notepad),
            "recycle" | "bin" => Some(Self::Recycle),
            "paint" | "draw" => Some(Self::Paint),
            "guestbook" | "sign" => Some(Self::Guestbook),
            "games" | "play" => Some(Self::Games),
            "mines" => Some(Self::Mines),
            "solitaire" => Some(Self::Solitaire),
            "snake" => Some(Self::Snake),
            "reversi" => Some(Self::Reversi),
            "typer" => Some(Self::Typer),
            "inbox" => Some(Self::Inbox),
            "pinball" => Some(Self::Pinball),
            "run" => Some(Self::Run),
            "display" | "settings" => Some(Self::Settings),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct WindowInstance {
    pub uid: u32,
    pub app: AppId,
    pub title: String,
    pub arg: Option<String>,
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
    pub z: u32,
    pub minimized: bool,
    pub maximized: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct BalloonTip {
    pub title: String,
    pub body: String,
}
