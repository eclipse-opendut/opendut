//! This crate serves as a component library for opendut-lea.
//!
//! All components which are generic enough so that
//! they could be used in another web-UI should
//! be extracted into this library.
//!
//! The goal is a clearer seperation to help with
//! structuring the code, but in particular also to
//! reduce compile times. By moving code into a separate
//! crate, we benefit from incremental compilation.


pub use breadcrumbs::{Breadcrumb, Breadcrumbs};
pub use buttons::button::SimpleButton;
pub use buttons::collapse_button::CollapseButton;
pub use buttons::confirmation_button::ConfirmationButton;
pub use buttons::doorhanger_button::DoorhangerButton;
pub use buttons::icon_button::IconButton;
pub use buttons::copy_to_clipboard_button::CopyToClipboardButton;
pub use divider::Divider;
pub use doorhanger::{Doorhanger, DoorhangerAlignment};
pub use error_indicator::ErrorIndicator;
pub use error_message::{ErrorMessage, ErrorMessageTableRow, ErrorText, ErrorMessageType};
pub use icon_text::{IconText, IconTextDistance};
pub use intials_avatar::{ProfilePicture, ProfilePictureSize};
pub use inputs::default_value::DefaultValue;
pub use inputs::readonly_input::ReadOnlyInput;
pub use inputs::user_input::UserInput;
pub use inputs::user_select::{SelectionOption, UserSelect};
pub use inputs::user_textarea::UserTextarea;
pub use inputs::vector_user_input::VectorUserInput;
pub use inputs::{InputType, UserInputError, UserInputValue, user_input_to_string};
pub use loading_spinner::LoadingSpinner;
pub use messages::info_message::InfoMessage;
pub use messages::warning_message::WarningMessage;
pub use page::BasePageContainer;
pub use tables::multiple_selection_table::{CollapsableInfo, MultipleSelectionTable, MultipleSelectionTableCell, MultipleSelectionTableRow, };
pub use tables::overview_table::{OverviewTable, OverviewTableCell, OverviewTableRow, TableHeading, };
pub use tables::selection_table::{SelectionTable, SelectionTableCell, SelectionTableRow};
pub use tables::TableDisplayType;
pub use tag::Tag;
pub use tag_from_list::TagFromList;
pub use toast::{use_toaster, Toast, ToastContent, ToastKind, Toaster};
pub use toggle::{Toggle, ToggleState};
pub use util::ior::Ior;
pub use util::net::UserNetworkInterfaceConfiguration;
pub use util::signal::{ButtonStateSignalProvider, ToggleSignal, Toggled};
pub use util::table_row_selection::has_text_selection;

pub mod health;
pub mod tabs;
pub mod tooltip;

mod breadcrumbs;
mod buttons;
mod divider;
mod doorhanger;
mod error_indicator;
mod error_message;
mod icon_text;
mod intials_avatar;
mod inputs;
mod loading_spinner;
mod messages;
mod page;
mod tables;
mod tag;
mod tag_from_list;
mod toast;
mod toggle;
mod util;

pub const NON_BREAKING_SPACE: &str = "\u{a0}";

#[derive(Clone, Copy, Debug)]
#[allow(dead_code)]
pub enum FontAwesomeIcon {
    ArrowsRotate,
    At,
    Bars,
    Calendar,
    Check,
    ChevronDown,
    ChevronUp,
    Circle,
    CircleExclamation,
    CircleFadeAnimation,
    Cluster,
    Code,
    Copy,
    Dashboard,
    Downloads,
    Duplicate,
    Edit,
    EllipsisVertical,
    Email,
    ExternalLink,
    Layer,
    Group,
    Link,
    OpenPage,
    Peers,
    Play,
    Plus,
    Retry,
    Save,
    Shield,
    SignOut,
    Tag,
    TrashCan,
    TriangleExclamation,
    XMark,
}

impl FontAwesomeIcon {

    pub fn as_class(&self) -> &'static str {
        match self {
            FontAwesomeIcon::ArrowsRotate => "fa-solid fa-arrows-rotate",
            FontAwesomeIcon::At => "fa-solid fa-at",
            FontAwesomeIcon::Bars => "fa-solid fa-bars",
            FontAwesomeIcon::Calendar => "fa-regular fa-calendar",
            FontAwesomeIcon::Check => "fa-solid fa-check",
            FontAwesomeIcon::ChevronDown => "fa-solid fa-chevron-down",
            FontAwesomeIcon::ChevronUp => "fa-solid fa-chevron-up",
            FontAwesomeIcon::Circle => "fa-solid fa-circle",
            FontAwesomeIcon::CircleExclamation => "fa-solid fa-circle-exclamation",
            FontAwesomeIcon::CircleFadeAnimation => "fa-solid fa-circle fa-fade",
            FontAwesomeIcon::Cluster => "fa-solid fa-circle-nodes",
            FontAwesomeIcon::Code => "fa-solid fa-code",
            FontAwesomeIcon::Copy => "fa-regular fa-copy",
            FontAwesomeIcon::Dashboard => "fa-solid fa-gauge-high",
            FontAwesomeIcon::Downloads => "fa-solid fa-download",
            FontAwesomeIcon::Duplicate => "fa-solid fa-clone",
            FontAwesomeIcon::Edit => "fa-solid fa-pen",
            FontAwesomeIcon::EllipsisVertical => "fa-solid fa-ellipsis-vertical",
            FontAwesomeIcon::Email => "fa-regular fa-envelope",
            FontAwesomeIcon::ExternalLink => "fa-solid fa-arrow-up-right-from-square",
            FontAwesomeIcon::Group => "fa-solid fa-users",
            FontAwesomeIcon::Layer => "fa-solid fa-layer-group",
            FontAwesomeIcon::Link => "fa-solid fa-link",
            FontAwesomeIcon::OpenPage => "fa-solid fa-arrow-up-right-from-square",
            FontAwesomeIcon::Peers => "fa-solid fa-microchip",
            FontAwesomeIcon::Play => "fa-solid fa-play",
            FontAwesomeIcon::Plus => "fa-solid fa-plus",
            FontAwesomeIcon::Retry => "fa-solid fa-rotate-right",
            FontAwesomeIcon::Save => "fa-solid fa-save",
            FontAwesomeIcon::Shield => "fa-solid fa-shield-halved",
            FontAwesomeIcon::SignOut => "fas fa-sign-out-alt",
            FontAwesomeIcon::Tag => "fa-solid fa-tag",
            FontAwesomeIcon::TrashCan => "fa-solid fa-trash-can",
            FontAwesomeIcon::TriangleExclamation => "fa-solid fa-triangle-exclamation",
            FontAwesomeIcon::XMark => "fa-solid fa-xmark",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Default)]
#[allow(dead_code)]
pub enum ButtonState {
    #[default]
    Enabled,
    Loading,
    Disabled,
    Hidden,
}

impl ButtonState {
    pub fn as_class(&self) -> &'static str {
        match self {
            ButtonState::Loading => "is-loading",
            ButtonState::Hidden => "is-hidden",
            _ => ""
        }
    }
}

#[derive(Clone, Copy, Debug, Default)]
#[allow(dead_code)]
pub enum ButtonColor {
    #[default]
    White,
    None,
    Danger,
    Info,
    InfoLight,
    Light,
    Link,
    Primary,
    Success,
    TextDanger,
    TextWarning,
    Warning,
}

impl ButtonColor {

    pub fn as_class(&self) -> &'static str {
        match self {
            ButtonColor::None => "is-text",
            ButtonColor::Danger => "is-danger",
            ButtonColor::Info => "is-info",
            ButtonColor::InfoLight => "is-info is-light",
            ButtonColor::Light => "is-light",
            ButtonColor::Link => "is-link",
            ButtonColor::Primary => "is-primary",
            ButtonColor::Success => "is-success",
            ButtonColor::TextDanger => "is-white has-text-danger",
            ButtonColor::TextWarning => "is-white has-text-warning",
            ButtonColor::Warning => "is-warning",
            ButtonColor::White => "is-white",
        }
    }
}

#[derive(Clone, Copy, Debug, Default)]
#[allow(dead_code)]
pub enum ButtonSize {
    #[default]
    Normal,
    Small,
    Medium,
    Large,
}

impl ButtonSize {

    pub fn as_class(&self) -> &'static str {
        match self {
            ButtonSize::Small => "is-small",
            ButtonSize::Normal => "",
            ButtonSize::Medium => "is-medium",
            ButtonSize::Large => "is-large",
        }
    }
}

#[derive(Clone, Copy)]
pub struct Hsl(pub i32, pub i32, pub i32);

pub enum ProfilePictureColors {
    DarkRed,
    Red,
    Orange,
    Yellow,
    LightGreen,
    DarkGreen,
    LightBlue,
    Blue,
    DarkBlue,
    Purple,
    Pink,
    Grey,
    Brown
}

impl ProfilePictureColors {
    pub fn get_hsl(&self) -> Hsl {
        match self {
            Self::DarkRed => Hsl(355, 76, 36),
            Self::Red => Hsl(356, 83, 41),
            Self::Orange => Hsl(31, 100, 48),
            Self::Yellow => Hsl(41, 100, 53),
            Self::LightGreen => Hsl(78, 51, 38),
            Self::DarkGreen => Hsl(146, 43, 30),
            Self::LightBlue => Hsl(173, 65, 40),
            Self::Blue => Hsl(217, 100, 56),
            Self::DarkBlue => Hsl(220, 54, 25),
            Self::Purple => Hsl(294, 42, 42),
            Self::Pink => Hsl(334, 100, 50),
            Self::Grey => Hsl(0, 0, 35),
            Self::Brown => Hsl(20, 18, 44),
        }
    }

    pub fn get_vec() -> Vec<Self> {
        vec![
            Self::DarkRed,
            Self::Red,
            Self::Orange,
            Self::Yellow,
            Self::LightGreen,
            Self::DarkGreen,
            Self::LightBlue,
            Self::Blue,
            Self::DarkBlue,
            Self::Purple,
            Self::Pink,
            Self::Grey,
            Self::Brown,
        ]
    }
}
