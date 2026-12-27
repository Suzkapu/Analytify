//! What a browser would tell the app about a click or a changed field.

use dioxus::html::{
    AnimationData, CancelData, ClipboardData, CompositionData, DragData, FileData, FocusData,
    FormData, FormValue, HasFileData, HasFormData, HasKeyboardData, HasMouseData,
    HtmlEventConverter, ImageData, KeyboardData, MediaData, ModifiersInteraction, MountedData,
    MouseData, PlatformEventData, PointerData, RenderedElementBacking, ResizeData, ScrollData,
    SelectionData, ToggleData, TouchData, TransitionData, VisibleData, WheelData,
    geometry::{ClientPoint, ElementPoint, PagePoint, ScreenPoint},
    input_data::keyboard_types::{Code, Key, Location, Modifiers},
    input_data::{MouseButton, MouseButtonSet},
    point_interaction::{InteractionElementOffset, InteractionLocation, PointerInteraction},
};
use std::{any::Any, cell::RefCell, future::Future, pin::Pin, rc::Rc, sync::Once};

/// A press of the main button, without any key.
#[derive(Clone, Copy)]
pub struct Click;

/// A field with a new value, or a form that is sent.
#[derive(Clone)]
pub struct Typed(pub String);

#[derive(Clone)]
pub struct Pressed(pub Key);

/// An element that just arrived. It writes its name down when it gets the focus.
#[derive(Clone)]
pub struct Arrived {
    pub name: String,
    pub focus: Rc<RefCell<String>>,
}

impl InteractionLocation for Click {
    fn client_coordinates(&self) -> ClientPoint {
        ClientPoint::zero()
    }
    fn screen_coordinates(&self) -> ScreenPoint {
        ScreenPoint::zero()
    }
    fn page_coordinates(&self) -> PagePoint {
        PagePoint::zero()
    }
}
impl InteractionElementOffset for Click {
    fn element_coordinates(&self) -> ElementPoint {
        ElementPoint::zero()
    }
}
impl ModifiersInteraction for Click {
    fn modifiers(&self) -> Modifiers {
        Modifiers::empty()
    }
}
impl PointerInteraction for Click {
    fn trigger_button(&self) -> Option<MouseButton> {
        Some(MouseButton::Primary)
    }
    fn held_buttons(&self) -> MouseButtonSet {
        MouseButtonSet::empty()
    }
}
impl HasMouseData for Click {
    fn as_any(&self) -> &dyn Any {
        self
    }
}

impl HasFileData for Typed {
    fn files(&self) -> Vec<FileData> {
        Vec::new()
    }
}
impl HasFormData for Typed {
    fn value(&self) -> String {
        self.0.clone()
    }
    fn valid(&self) -> bool {
        true
    }
    fn values(&self) -> Vec<(String, FormValue)> {
        Vec::new()
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
}

impl ModifiersInteraction for Pressed {
    fn modifiers(&self) -> Modifiers {
        Modifiers::empty()
    }
}
impl HasKeyboardData for Pressed {
    fn key(&self) -> Key {
        self.0.clone()
    }
    fn code(&self) -> Code {
        Code::Unidentified
    }
    fn location(&self) -> Location {
        Location::Standard
    }
    fn is_auto_repeating(&self) -> bool {
        false
    }
    fn is_composing(&self) -> bool {
        false
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
}

impl RenderedElementBacking for Arrived {
    fn as_any(&self) -> &dyn Any {
        self
    }
    fn set_focus(
        &self,
        focus: bool,
    ) -> Pin<Box<dyn Future<Output = dioxus::html::MountedResult<()>>>> {
        if focus {
            self.focus.replace(self.name.clone());
        }
        Box::pin(std::future::ready(Ok(())))
    }
}

struct Converter;

fn read<T: Clone + 'static>(event: &PlatformEventData) -> T {
    let found = event.downcast::<T>().cloned();
    found.expect("this event brings something else")
}

/// Events that no test needs yet.
macro_rules! missing {
    ($($name:ident -> $data:ident),* $(,)?) => {
        $(fn $name(&self, _: &PlatformEventData) -> $data {
            unimplemented!(stringify!($name))
        })*
    };
}

impl HtmlEventConverter for Converter {
    fn convert_mouse_data(&self, event: &PlatformEventData) -> MouseData {
        read::<Click>(event).into()
    }
    fn convert_form_data(&self, event: &PlatformEventData) -> FormData {
        read::<Typed>(event).into()
    }
    fn convert_keyboard_data(&self, event: &PlatformEventData) -> KeyboardData {
        read::<Pressed>(event).into()
    }
    fn convert_mounted_data(&self, event: &PlatformEventData) -> MountedData {
        read::<Arrived>(event).into()
    }
    missing! {
        convert_animation_data -> AnimationData,
        convert_cancel_data -> CancelData,
        convert_clipboard_data -> ClipboardData,
        convert_composition_data -> CompositionData,
        convert_drag_data -> DragData,
        convert_focus_data -> FocusData,
        convert_image_data -> ImageData,
        convert_media_data -> MediaData,
        convert_pointer_data -> PointerData,
        convert_resize_data -> ResizeData,
        convert_scroll_data -> ScrollData,
        convert_selection_data -> SelectionData,
        convert_toggle_data -> ToggleData,
        convert_touch_data -> TouchData,
        convert_transition_data -> TransitionData,
        convert_visible_data -> VisibleData,
        convert_wheel_data -> WheelData,
    }
}

/// Every test calls this, and the first one counts.
pub fn prepare() {
    static ONCE: Once = Once::new();
    ONCE.call_once(|| dioxus::html::set_event_converter(Box::new(Converter)));
}
