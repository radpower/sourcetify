//! Inline monochrome Lucide/Phosphor-style SVG icon registry for Sourcetify.
//!
//! All `svg::Handle` instances are initialized lazily once in a static cache (`OnceLock`)
//! so `view()` performs zero SVG string allocation or parsing per 120fps frame.

use std::sync::OnceLock;

use iced::widget::svg;
use iced::{Color, ContentFit, Length};

/// Canonical icon identifiers defined in `docs/design/01-tokens-and-theme.md` + `BrandLogo`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum IconId {
    // Brand
    BrandLogo,
    // Navigation & Shell
    Home,
    Search,
    Library,
    ChevronLeft,
    ChevronRight,
    ChevronDown,
    SidebarCollapse,
    SidebarExpand,
    Plus,
    Pin,
    MoreHorizontal,
    Command,
    Settings,
    User,
    // Window Controls (Windows 11)
    WindowMinimize,
    WindowMaximize,
    WindowRestore,
    WindowClose,
    // Playback & Audio
    Play,
    Pause,
    SkipBack,
    SkipForward,
    Shuffle,
    Repeat,
    RepeatOne,
    HeartOutline,
    HeartFilled,
    VolumeHigh,
    VolumeLow,
    VolumeMute,
    SpeakerConnect,
    Lyrics,
    QueueList,
    Waveform,
    // Status & Actions
    Check,
    CheckCircle,
    AlertTriangle,
    AlertCircle,
    Info,
    Copy,
    ExternalLink,
    RefreshCw,
    Trash,
    Folder,
    Download,
    Filter,
    X,
}

/// Icon size presets matching `docs/design/01-tokens-and-theme.md`.
pub struct IconSize;

impl IconSize {
    pub const XS: f32 = 14.0;
    pub const SM: f32 = 16.0;
    pub const MD: f32 = 18.0;
    pub const LG: f32 = 20.0;
    pub const XL: f32 = 24.0;
    pub const HERO: f32 = 28.0;
}

impl IconId {
    const COUNT: usize = 48;

    #[inline]
    const fn index(self) -> usize {
        match self {
            Self::Home => 0,
            Self::Search => 1,
            Self::Library => 2,
            Self::ChevronLeft => 3,
            Self::ChevronRight => 4,
            Self::ChevronDown => 5,
            Self::SidebarCollapse => 6,
            Self::SidebarExpand => 7,
            Self::Plus => 8,
            Self::Pin => 9,
            Self::MoreHorizontal => 10,
            Self::Command => 11,
            Self::Settings => 12,
            Self::User => 13,
            Self::WindowMinimize => 14,
            Self::WindowMaximize => 15,
            Self::WindowRestore => 16,
            Self::WindowClose => 17,
            Self::Play => 18,
            Self::Pause => 19,
            Self::SkipBack => 20,
            Self::SkipForward => 21,
            Self::Shuffle => 22,
            Self::Repeat => 23,
            Self::RepeatOne => 24,
            Self::HeartOutline => 25,
            Self::HeartFilled => 26,
            Self::VolumeHigh => 27,
            Self::VolumeLow => 28,
            Self::VolumeMute => 29,
            Self::SpeakerConnect => 30,
            Self::Lyrics => 31,
            Self::QueueList => 32,
            Self::Waveform => 33,
            Self::Check => 34,
            Self::CheckCircle => 35,
            Self::AlertTriangle => 36,
            Self::AlertCircle => 37,
            Self::Info => 38,
            Self::Copy => 39,
            Self::ExternalLink => 40,
            Self::RefreshCw => 41,
            Self::Trash => 42,
            Self::Folder => 43,
            Self::Download => 44,
            Self::Filter => 45,
            Self::X => 46,
            Self::BrandLogo => 47,
        }
    }

    const ALL: [Self; Self::COUNT] = [
        Self::Home,
        Self::Search,
        Self::Library,
        Self::ChevronLeft,
        Self::ChevronRight,
        Self::ChevronDown,
        Self::SidebarCollapse,
        Self::SidebarExpand,
        Self::Plus,
        Self::Pin,
        Self::MoreHorizontal,
        Self::Command,
        Self::Settings,
        Self::User,
        Self::WindowMinimize,
        Self::WindowMaximize,
        Self::WindowRestore,
        Self::WindowClose,
        Self::Play,
        Self::Pause,
        Self::SkipBack,
        Self::SkipForward,
        Self::Shuffle,
        Self::Repeat,
        Self::RepeatOne,
        Self::HeartOutline,
        Self::HeartFilled,
        Self::VolumeHigh,
        Self::VolumeLow,
        Self::VolumeMute,
        Self::SpeakerConnect,
        Self::Lyrics,
        Self::QueueList,
        Self::Waveform,
        Self::Check,
        Self::CheckCircle,
        Self::AlertTriangle,
        Self::AlertCircle,
        Self::Info,
        Self::Copy,
        Self::ExternalLink,
        Self::RefreshCw,
        Self::Trash,
        Self::Folder,
        Self::Download,
        Self::Filter,
        Self::X,
        Self::BrandLogo,
    ];
}

/// Returns the cached `iced::widget::svg::Handle` for `id` (zero allocation per frame).
#[must_use]
pub fn handle(id: IconId) -> svg::Handle {
    static CACHE: OnceLock<[svg::Handle; IconId::COUNT]> = OnceLock::new();
    let handles =
        CACHE.get_or_init(|| IconId::ALL.map(|icon| svg::Handle::from_memory(svg_bytes(icon))));
    handles[id.index()].clone()
}

/// Builds a crisp tinted `iced::widget::Svg` icon at `(size x size)` px.
#[must_use]
pub fn icon<'a>(id: IconId, size: f32, color: Color) -> svg::Svg<'a> {
    svg::Svg::new(handle(id))
        .width(Length::Fixed(size))
        .height(Length::Fixed(size))
        .content_fit(ContentFit::Contain)
        .style(move |_theme, _status| svg::Style { color: Some(color) })
}

const fn svg_bytes(id: IconId) -> &'static [u8] {
    match id {
        IconId::BrandLogo => br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none"><path d="M9.0 19.6 A 8.4 8.4 0 1 1 15.0 19.6 L 13.9 17.3 A 5.9 5.9 0 1 0 10.1 17.3 Z" fill="#ffffff"/><path d="M 8.6 10.5 Q 12.1 8.7 15.5 10.9" stroke="#ffffff" stroke-width="1.65" stroke-linecap="round"/><path d="M 9.3 13.1 Q 12.1 11.7 14.9 13.4" stroke="#ffffff" stroke-width="1.5" stroke-linecap="round"/><path d="M 10.0 15.6 Q 12.1 14.5 14.2 15.8" stroke="#ffffff" stroke-width="1.35" stroke-linecap="round"/></svg>"##,
        IconId::Home => br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="#ffffff" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round"><path d="M3 10.5L12 3l9 7.5"/><path d="M5 9.5V20a1 1 0 0 0 1 1h4v-6h4v6h4a1 1 0 0 0 1-1V9.5"/></svg>"##,
        IconId::Search => br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="#ffffff" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round"><circle cx="11" cy="11" r="7"/><path d="m20 20-3.5-3.5"/></svg>"##,
        IconId::Library => br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="#ffffff" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round"><path d="M4 5v14"/><path d="M9 5v14"/><path d="m14 6 5 13"/></svg>"##,
        IconId::ChevronLeft => br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="#ffffff" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round"><path d="m15 18-6-6 6-6"/></svg>"##,
        IconId::ChevronRight => br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="#ffffff" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round"><path d="m9 18 6-6-6-6"/></svg>"##,
        IconId::ChevronDown => br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="#ffffff" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round"><path d="m6 9 6 6 6-6"/></svg>"##,
        IconId::SidebarCollapse => br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="#ffffff" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round"><rect x="3" y="4" width="18" height="16" rx="2"/><path d="M9 4v16"/><path d="m16 15-3-3 3-3"/></svg>"##,
        IconId::SidebarExpand => br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="#ffffff" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round"><rect x="3" y="4" width="18" height="16" rx="2"/><path d="M9 4v16"/><path d="m14 9 3 3-3 3"/></svg>"##,
        IconId::Plus => br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="#ffffff" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round"><path d="M12 5v14"/><path d="M5 12h14"/></svg>"##,
        IconId::Pin => br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="#ffffff" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round"><path d="M12 17v5"/><path d="M9 10.76a2 2 0 0 1-1.11 1.79l-1.78.9A2 2 0 0 0 5 15.24V17h14v-1.76a2 2 0 0 0-1.11-1.79l-1.78-.9A2 2 0 0 1 15 10.76V6a1 1 0 0 0-1-1h-4a1 1 0 0 0-1 1z"/></svg>"##,
        IconId::MoreHorizontal => br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="#ffffff"><circle cx="5" cy="12" r="1.75"/><circle cx="12" cy="12" r="1.75"/><circle cx="19" cy="12" r="1.75"/></svg>"##,
        IconId::Command => br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="#ffffff" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round"><path d="M18 3a3 3 0 0 0-3 3v12a3 3 0 0 0 3 3 3 3 0 0 0 3-3 3 3 0 0 0-3-3H6a3 3 0 0 0-3 3 3 3 0 0 0 3 3 3 3 0 0 0 3-3V6a3 3 0 0 0-3-3 3 3 0 0 0-3 3 3 3 0 0 0 3 3h12a3 3 0 0 0 3-3 3 3 0 0 0-3-3z"/></svg>"##,
        IconId::Settings => br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="#ffffff" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round"><circle cx="12" cy="12" r="3"/><path d="M19.4 15a1.65 1.65 0 0 0 .33 1.82l.06.06a2 2 0 1 1-2.83 2.83l-.06-.06a1.65 1.65 0 0 0-1.82-.33 1.65 1.65 0 0 0-1 1.51V21a2 2 0 1 1-4 0v-.09A1.65 1.65 0 0 0 9 19.4a1.65 1.65 0 0 0-1.82.33l-.06.06a2 2 0 1 1-2.83-2.83l.06-.06a1.65 1.65 0 0 0 .33-1.82 1.65 1.65 0 0 0-1.51-1H3a2 2 0 1 1 0-4h.09A1.65 1.65 0 0 0 4.6 9a1.65 1.65 0 0 0-.33-1.82l-.06-.06a2 2 0 1 1 2.83-2.83l.06.06a1.65 1.65 0 0 0 1.82.33H9a1.65 1.65 0 0 0 1-1.51V3a2 2 0 1 1 4 0v.09a1.65 1.65 0 0 0 1 1.51 1.65 1.65 0 0 0 1.82-.33l.06-.06a2 2 0 1 1 2.83 2.83l-.06.06a1.65 1.65 0 0 0-.33 1.82V9c.26.604.852.997 1.51 1H21a2 2 0 1 1 0 4h-.09a1.65 1.65 0 0 0-1.51 1z"/></svg>"##,
        IconId::User => br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="#ffffff" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round"><circle cx="12" cy="8" r="4"/><path d="M4 20a8 8 0 0 1 16 0"/></svg>"##,
        IconId::WindowMinimize => br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="#ffffff" stroke-width="1.75" stroke-linecap="round"><path d="M5 12h14"/></svg>"##,
        IconId::WindowMaximize => br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="#ffffff" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round"><rect x="5" y="5" width="14" height="14" rx="1.5"/></svg>"##,
        IconId::WindowRestore => br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="#ffffff" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round"><rect x="4" y="8" width="12" height="12" rx="1.5"/><path d="M8 8V5.5A1.5 1.5 0 0 1 9.5 4H19a1.5 1.5 0 0 1 1.5 1.5V15a1.5 1.5 0 0 1-1.5 1.5H16"/></svg>"##,
        IconId::WindowClose => br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="#ffffff" stroke-width="1.75" stroke-linecap="round"><path d="M6 6l12 12"/><path d="M18 6L6 18"/></svg>"##,
        IconId::Play => br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="#ffffff"><path d="M7 4.8c0-.8.88-1.28 1.56-.84l11.2 7.2a1 1 0 0 1 0 1.68l-11.2 7.2A1 1 0 0 1 7 19.2z"/></svg>"##,
        IconId::Pause => br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="#ffffff"><rect x="6" y="4" width="4.2" height="16" rx="1.2"/><rect x="13.8" y="4" width="4.2" height="16" rx="1.2"/></svg>"##,
        IconId::SkipBack => br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="#ffffff"><rect x="4.5" y="5" width="2.2" height="14" rx="1"/><path d="M18.5 5.6a.9.9 0 0 0-1.4-.75l-9.2 6.4a.9.9 0 0 0 0 1.5l9.2 6.4a.9.9 0 0 0 1.4-.75z"/></svg>"##,
        IconId::SkipForward => br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="#ffffff"><rect x="17.3" y="5" width="2.2" height="14" rx="1"/><path d="M5.5 5.6a.9.9 0 0 1 1.4-.75l9.2 6.4a.9.9 0 0 1 0 1.5l-9.2 6.4a.9.9 0 0 1-1.4-.75z"/></svg>"##,
        IconId::Shuffle => br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="#ffffff" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round"><path d="M16 3h5v5"/><path d="M4 20 21 3"/><path d="M21 16v5h-5"/><path d="M15 15l6 6"/><path d="M4 4l5 5"/></svg>"##,
        IconId::Repeat => br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="#ffffff" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round"><path d="m17 2 4 4-4 4"/><path d="M3 11V9a4 4 0 0 1 4-4h14"/><path d="m7 22-4-4 4-4"/><path d="M21 13v2a4 4 0 0 1-4 4H3"/></svg>"##,
        IconId::RepeatOne => br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="#ffffff" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round"><path d="m17 2 4 4-4 4"/><path d="M3 11V9a4 4 0 0 1 4-4h14"/><path d="m7 22-4-4 4-4"/><path d="M21 13v2a4 4 0 0 1-4 4H3"/><path d="M11 10h1v4"/></svg>"##,
        IconId::HeartOutline => br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="#ffffff" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round"><path d="M19.5 12.57 12 20l-7.5-7.43A4.9 4.9 0 0 1 12 6.08a4.9 4.9 0 0 1 7.5 6.49z"/></svg>"##,
        IconId::HeartFilled => br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="#ffffff"><path d="M12 21.1 3.79 13.3A5.4 5.4 0 0 1 12 6.05a5.4 5.4 0 0 1 8.21 7.25z"/></svg>"##,
        IconId::VolumeHigh => br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="#ffffff" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round"><polygon points="11 5 6 9 2 9 2 15 6 15 11 19 11 5"/><path d="M15.54 8.46a5 5 0 0 1 0 7.07"/><path d="M19.07 4.93a10 10 0 0 1 0 14.14"/></svg>"##,
        IconId::VolumeLow => br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="#ffffff" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round"><polygon points="11 5 6 9 2 9 2 15 6 15 11 19 11 5"/><path d="M15.54 8.46a5 5 0 0 1 0 7.07"/></svg>"##,
        IconId::VolumeMute => br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="#ffffff" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round"><polygon points="11 5 6 9 2 9 2 15 6 15 11 19 11 5"/><path d="m22 9-6 6"/><path d="m16 9 6 6"/></svg>"##,
        IconId::SpeakerConnect => br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="#ffffff" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round"><rect x="4" y="3" width="16" height="14" rx="2"/><circle cx="12" cy="10" r="3"/><path d="M8 21h8"/><path d="M12 17v4"/></svg>"##,
        IconId::Lyrics => br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="#ffffff" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round"><path d="M12 3a3 3 0 0 0-3 3v5a3 3 0 0 0 6 0V6a3 3 0 0 0-3-3z"/><path d="M19 11a7 7 0 0 1-14 0"/><path d="M12 18v3"/><path d="M8 21h8"/></svg>"##,
        IconId::QueueList => br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="#ffffff" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round"><path d="M4 6h16"/><path d="M4 12h12"/><path d="M4 18h8"/><path d="m16 16 4 2.5-4 2.5z"/></svg>"##,
        IconId::Waveform => br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="#ffffff" stroke-width="1.75" stroke-linecap="round"><path d="M4 10v4"/><path d="M8 7v10"/><path d="M12 4v16"/><path d="M16 8v8"/><path d="M20 11v2"/></svg>"##,
        IconId::Check => br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="#ffffff" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="m5 12 5 5L20 7"/></svg>"##,
        IconId::CheckCircle => br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="#ffffff" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round"><circle cx="12" cy="12" r="9"/><path d="m8.5 12.5 2.5 2.5 4.5-5"/></svg>"##,
        IconId::AlertTriangle => br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="#ffffff" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round"><path d="m10.29 3.86-8.4 14.5A2 2 0 0 0 3.6 21h16.8a2 2 0 0 0 1.71-2.64l-8.4-14.5a2 2 0 0 0-3.42 0z"/><path d="M12 9v4"/><path d="M12 17h.01"/></svg>"##,
        IconId::AlertCircle => br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="#ffffff" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round"><circle cx="12" cy="12" r="9"/><path d="M12 8v4"/><path d="M12 16h.01"/></svg>"##,
        IconId::Info => br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="#ffffff" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round"><circle cx="12" cy="12" r="9"/><path d="M12 16v-4"/><path d="M12 8h.01"/></svg>"##,
        IconId::Copy => br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="#ffffff" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round"><rect x="9" y="9" width="11" height="11" rx="2"/><path d="M5 15H4a2 2 0 0 1-2-2V4a2 2 0 0 1 2-2h9a2 2 0 0 1 2 2v1"/></svg>"##,
        IconId::ExternalLink => br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="#ffffff" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round"><path d="M15 3h6v6"/><path d="M10 14 21 3"/><path d="M18 13v6a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V8a2 2 0 0 1 2-2h6"/></svg>"##,
        IconId::RefreshCw => br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="#ffffff" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round"><path d="M21 12a9 9 0 0 0-9-9 9.75 9.75 0 0 0-6.74 2.74L3 8"/><path d="M3 3v5h5"/><path d="M3 12a9 9 0 0 0 9 9 9.75 9.75 0 0 0 6.74-2.74L21 16"/><path d="M16 16h5v5"/></svg>"##,
        IconId::Trash => br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="#ffffff" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round"><path d="M3 6h18"/><path d="M8 6V4a1 1 0 0 1 1-1h6a1 1 0 0 1 1 1v2"/><path d="M19 6l-1 14a2 2 0 0 1-2 2H8a2 2 0 0 1-2-2L5 6"/></svg>"##,
        IconId::Folder => br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="#ffffff" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round"><path d="M3 7a2 2 0 0 1 2-2h4l2 2h8a2 2 0 0 1 2 2v8a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2z"/></svg>"##,
        IconId::Download => br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="#ffffff" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round"><path d="M12 3v12"/><path d="m7 10 5 5 5-5"/><path d="M5 21h14"/></svg>"##,
        IconId::Filter => br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="#ffffff" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round"><polygon points="3 5 21 5 14 13 14 19 10 21 10 13 3 5"/></svg>"##,
        IconId::X => br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="#ffffff" stroke-width="1.75" stroke-linecap="round"><path d="M18 6 6 18"/><path d="m6 6 12 12"/></svg>"##,
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::*;
    use crate::tokens::Palette;

    #[test]
    fn all_48_svg_icon_handles_are_non_empty_and_unique() {
        assert_eq!(IconId::ALL.len(), 48);

        let mut seen_indices = HashSet::new();
        let mut seen_handle_ids = HashSet::new();

        for id in IconId::ALL {
            assert!(
                seen_indices.insert(id.index()),
                "duplicate icon index for {id:?}"
            );

            let h = handle(id);
            assert!(
                seen_handle_ids.insert(h.id()),
                "duplicate SVG handle id for {id:?}"
            );

            match h.data() {
                iced::advanced::svg::Data::Bytes(bytes) => {
                    assert!(!bytes.is_empty(), "empty SVG bytes for {id:?}");
                    let xml = std::str::from_utf8(bytes).expect("SVG must be valid UTF-8");
                    assert!(xml.contains("<svg"), "missing <svg tag for {id:?}");
                    assert!(xml.contains("</svg>"), "missing </svg> tag for {id:?}");
                    assert!(
                        xml.contains("viewBox=\"0 0 24 24\""),
                        "expected 24x24 viewBox for {id:?}"
                    );
                }
                iced::advanced::svg::Data::Path(_) => {
                    panic!("expected inline SVG bytes for {id:?}");
                }
            }

            let _widget = icon(id, IconSize::MD, Palette::TEXT_PRIMARY);
        }
    }
}
