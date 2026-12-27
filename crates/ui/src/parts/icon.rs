use dioxus::prelude::*;

/// The icons of the app, drawn for this project on a 24 × 24 grid.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Icon {
    Stats,
    History,
    Playlists,
    Compare,
    Friends,
    Sharing,
    League,
    Settings,
    Sliders,
    Bell,
    BellOff,
    Menu,
    More,
    Close,
    Minimise,
    Maximise,
    Restore,
    Back,
    Forward,
    Down,
    Up,
    Search,
    View,
    Calendar,
    Refresh,
    Plus,
    Check,
    Star,
    StarFilled,
    Flame,
    Copy,
    Link,
    User,
    Eye,
    Shield,
    Palette,
    External,
    Trash,
    ArrowOut,
    Heart,
    Send,
    Mail,
    Music,
    Drive,
    Cloud,
    Building,
    Document,
    Code,
    UserPlus,
    UserCheck,
    Accessible,
    Sort,
}

impl Icon {
    fn path(self) -> &'static str {
        match self {
            Self::Stats => "M5 20v-7M12 20V4M19 20v-11",
            Self::History => "M12 7v5l3.5 2M4 12a8 8 0 1 0 2.6-5.9M4 4v4h4",
            Self::Playlists => {
                "M4 6h10.5M4 12h7M4 18h6M18.5 17.5V6H21M18.5 17.5a2.4 2.4 0 1 1-4.8 0 2.4 2.4 0 0 1 4.8 0z"
            }
            Self::Compare => {
                "M6 4h12a2 2 0 0 1 2 2v12a2 2 0 0 1-2 2H6a2 2 0 0 1-2-2V6a2 2 0 0 1 2-2zM12 4v16"
            }
            Self::Friends => {
                "M12.5 8a3.5 3.5 0 1 1-7 0 3.5 3.5 0 0 1 7 0zM2.5 20c.4-3.6 2.8-5.5 6.5-5.5s6.1 1.9 6.5 5.5M16 4.8a3.5 3.5 0 0 1 0 6.4M18 14.8c2.1.7 3.3 2.5 3.5 5.2"
            }
            Self::Sharing => "M12 15V3.5M8 7l4-3.5L16 7M6 11H5v9.5h14V11h-1",
            Self::League => {
                "M7 4h10v6a5 5 0 0 1-10 0zM7 6H3.5c0 3 1.2 4.7 3.7 5M17 6h3.5c0 3-1.2 4.7-3.7 5M12 15v3.5M8 20.5h8"
            }
            Self::Settings => {
                "M8.45 5.85C9.3 5.32 8.72 2.98 10.66 2.49Q12 2.1 13.34 2.49C15.28 2.98 14.7 5.32 15.55 5.85C16.43 6.33 18.17 4.65 19.56 6.09Q20.57 7.05 20.9 8.4C21.45 10.33 19.13 11 19.1 12C19.13 13 21.45 13.67 20.9 15.6Q20.57 16.95 19.56 17.91C18.17 19.35 16.43 17.67 15.55 18.15C14.7 18.68 15.28 21.02 13.34 21.51Q12 21.9 10.66 21.51C8.72 21.02 9.3 18.68 8.45 18.15C7.57 17.67 5.83 19.35 4.44 17.91Q3.43 16.95 3.1 15.6C2.55 13.67 4.87 13 4.9 12C4.87 11 2.55 10.33 3.1 8.4Q3.43 7.05 4.44 6.09C5.83 4.65 7.57 6.33 8.45 5.85zM15 12a3 3 0 1 1-6 0 3 3 0 0 1 6 0z"
            }
            Self::Sliders => {
                "M4 7h9M17 7h3M4 17h3M11 17h9M17 7a2 2 0 1 1-4 0 2 2 0 0 1 4 0zM11 17a2 2 0 1 1-4 0 2 2 0 0 1 4 0z"
            }
            Self::Bell => "M6 16.5V11a6 6 0 0 1 12 0v5.5l1.5 1.5h-15zM10 21h4",
            Self::BellOff => {
                "M6 16.5V11c0-1.2.3-2.3.9-3.2M9.5 5.5A6 6 0 0 1 18 11v3M16 18H4.5L6 16.5M10 21h4M4 3l17 18"
            }
            Self::Menu => "M4 6.5h16M4 12h16M4 17.5h16",
            Self::More => "M5 12h.01M12 12h.01M19 12h.01",
            Self::Close => "M6 6l12 12M18 6L6 18",
            Self::Minimise => "M6 12h12",
            Self::Maximise => "M6.5 6.5h11v11h-11z",
            Self::Restore => "M6 9.5h8.5V18H6zM9.5 9.5V6H18v8.5h-3.5",
            Self::Back => "M14.5 5l-7 7 7 7",
            Self::Forward => "M9.5 5l7 7-7 7",
            Self::Down => "M6 9.5l6 6 6-6",
            Self::Up => "M6 14.5l6-6 6 6",
            Self::Search => "M17 10.5a6.5 6.5 0 1 1-13 0 6.5 6.5 0 0 1 13 0zM15.5 15.5L20.5 20.5",
            Self::View => {
                "M4 4h6.5v6.5H4zM13.5 4H20v6.5h-6.5zM4 13.5h6.5V20H4zM13.5 15H20M13.5 19H20"
            }
            Self::Calendar => "M4 6h16v14H4zM4 10.5h16M8.5 3.5v4M15.5 3.5v4",
            Self::Refresh => {
                "M4 11a8 8 0 0 1 13.8-4.5L20 9M20 4v5h-5M20 13a8 8 0 0 1-13.8 4.5L4 15M4 20v-5h5"
            }
            Self::Plus => "M12 5v14M5 12h14",
            Self::Check => "M5 12.5l4.5 4.5L19 7",
            Self::Star | Self::StarFilled => {
                "M12 3.5l2.6 5.5 6 .8-4.4 4.2 1.1 6L12 17.1 6.7 20l1.1-6L3.4 9.8l6-.8z"
            }
            Self::Flame => {
                "M12 21c-3.8 0-6.5-2.5-6.5-6 0-4.5 4.5-6 5-12 3.5 2 4.5 5 4 7.5 1-.3 1.7-1 2-2 1.3 1.7 2 3.8 2 6 0 4-2.7 6.5-6.5 6.5z"
            }
            Self::Copy => "M9 9h11v11H9zM5.5 15H4V4h11v1.5",
            Self::Link => {
                "M10 14a4 4 0 0 0 5.7 0l3-3A4 4 0 0 0 13 5.3l-1 1M14 10a4 4 0 0 0-5.7 0l-3 3A4 4 0 0 0 11 18.7l1-1"
            }
            Self::User => "M16 8a4 4 0 1 1-8 0 4 4 0 0 1 8 0zM4.5 20.5c.5-4 3.2-6 7.5-6s7 2 7.5 6",
            Self::Eye => {
                "M2.5 12C5 7.5 8.2 5.5 12 5.5s7 2 9.5 6.5c-2.5 4.5-5.7 6.5-9.5 6.5s-7-2-9.5-6.5zM15 12a3 3 0 1 1-6 0 3 3 0 0 1 6 0z"
            }
            Self::Shield => {
                "M12 3.5l7.5 2.5v5.5c0 4.5-2.7 7.5-7.5 9.5-4.8-2-7.5-5-7.5-9.5V6zM9 12l2.2 2.2L15 10"
            }
            Self::Palette => {
                "M12 3.5a8.5 8.5 0 0 0 0 17c1.5 0 2-.9 1.7-2-.5-1.8.4-3 2-3h2.3c1.7 0 2.5-1.3 2.5-3.2 0-5-3.8-8.8-8.5-8.8zM7.5 12h.01M10 8h.01M15 8h.01"
            }
            Self::External => "M13 5h6v6M19 5l-8.5 8.5M10 6H5v13h13v-5",
            Self::Trash => "M4.5 7h15M9.5 7V4h5v3M6.5 7l1 13.5h9l1-13.5M10.5 11v5.5M13.5 11v5.5",
            Self::ArrowOut => "M7.5 16.5l9-9M9 7.5h7.5V15",
            Self::Heart => {
                "M12 20C7 16 3.5 13 3.5 9A4.5 4.5 0 0 1 12 7a4.5 4.5 0 0 1 8.5 2c0 4-3.5 7-8.5 11z"
            }
            Self::Send => "M20.5 3.5L3.5 9.5l7 4 4 7zM10.5 13.5l4-4",
            Self::Mail => "M4 6h16v12H4zM4 7l8 6 8-6",
            Self::Music => {
                "M9 18V6l11-2v12M9 18a2.5 2.5 0 1 1-5 0 2.5 2.5 0 0 1 5 0zM20 16a2.5 2.5 0 1 1-5 0 2.5 2.5 0 0 1 5 0z"
            }
            Self::Drive => "M3.5 13L7 5.5h10l3.5 7.5v5.5h-17zM3.5 13h17M7 16h.01M10 16h.01",
            Self::Cloud => "M7 18.5a4 4 0 0 1-.5-8 5.8 5.8 0 0 1 11 1.3 3.4 3.4 0 0 1-.5 6.7z",
            Self::Building => {
                "M7 20.5v-17h10v17M7 11H3.5v9.5h17V8.5H17M10.5 7.5h3M10.5 11.5h3M10.5 15.5h3"
            }
            Self::Document => "M6 3.5h8l4.5 4.5v12.5H6zM14 3.5V8h4.5M9 12.5h6M9 16h6",
            Self::Code => "M8 6.5L2.5 12 8 17.5M16 6.5l5.5 5.5-5.5 5.5",
            Self::UserPlus => {
                "M13 8a3.8 3.8 0 1 1-7.6 0A3.8 3.8 0 0 1 13 8zM2.5 20c.4-3.7 2.9-5.6 6.7-5.6s6.3 1.9 6.7 5.6M19 8v6M16 11h6"
            }
            Self::UserCheck => {
                "M13 8a3.8 3.8 0 1 1-7.6 0A3.8 3.8 0 0 1 13 8zM2.5 20c.4-3.7 2.9-5.6 6.7-5.6s6.3 1.9 6.7 5.6M16 11l2 2 3.5-4"
            }
            Self::Accessible => {
                "M13.5 4.5a1.5 1.5 0 1 1-3 0 1.5 1.5 0 0 1 3 0zM5 8.5l5 1v4L8 20.5M19 8.5l-5 1v4l2 7M10 13.5h4"
            }
            Self::Sort => "M8 4v16M4.5 16.5L8 20l3.5-3.5M16 20V4M12.5 7.5L16 4l3.5 3.5",
        }
    }
}

/// Draws an icon. It is hidden from screen readers, so the control around it needs a label.
#[component]
pub fn Symbol(icon: Icon) -> Element {
    let filled = matches!(icon, Icon::StarFilled | Icon::Flame);
    rsx! {
        svg {
            class: "icon",
            view_box: "0 0 24 24",
            fill: if filled { "currentColor" } else { "none" },
            stroke: "currentColor",
            stroke_width: if icon == Icon::More { "3" } else { "1.8" },
            stroke_linecap: "round",
            stroke_linejoin: "round",
            "aria-hidden": "true",
            path { d: icon.path() }
        }
    }
}
