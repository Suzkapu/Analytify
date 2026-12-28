//! What a browser would tell the app about a click or a changed field.

use dioxus::html::{
    AnimationData, CancelData, ClipboardData, CompositionData, DragData, FileData, FocusData,
    FormData, FormValue, HasAnimationData, HasFileData, HasFocusData, HasFormData, HasImageData,
    HasKeyboardData, HasMouseData, HasVisibleData, HtmlEventConverter, ImageData, KeyboardData,
    MediaData, ModifiersInteraction, MountedData, MouseData, PlatformEventData, PointerData,
    RenderedElementBacking, ResizeData, ScrollData, SelectionData, ToggleData, TouchData,
    TransitionData, VisibleData, WheelData,
    geometry::{ClientPoint, ElementPoint, PagePoint, PixelsRect, ScreenPoint},
    input_data::keyboard_types::{Code, Key, Location, Modifiers},
    input_data::{MouseButton, MouseButtonSet},
    point_interaction::{InteractionElementOffset, InteractionLocation, PointerInteraction},
};
use std::{any::Any, cell::RefCell, future::Future, pin::Pin, rc::Rc, sync::Once};

/// A press on something.
#[derive(Clone, Copy)]
pub struct Click {
    pub button: MouseButton,
    pub keys: Modifiers,
}

impl Click {
    /// The main button, without any key.
    pub const PLAIN: Self = Self {
        button: MouseButton::Primary,
        keys: Modifiers::empty(),
    };
}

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
    /// Left, top, width and height in the window. Without a window nobody knows.
    pub place: Option<[f64; 4]>,
}

/// An animation with this name is over.
#[derive(Clone)]
pub struct Ended(pub String);

/// An element came into view or left it.
#[derive(Clone, Copy)]
pub struct Seen(pub bool);

#[derive(Clone, Copy)]
pub struct Focused;

/// A picture that could not be loaded.
#[derive(Clone, Copy)]
pub struct Broken;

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
        self.keys
    }
}
impl PointerInteraction for Click {
    fn trigger_button(&self) -> Option<MouseButton> {
        Some(self.button)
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
    fn get_client_rect(
        &self,
    ) -> Pin<Box<dyn Future<Output = dioxus::html::MountedResult<PixelsRect>>>> {
        let place = self.place.map(|[left, top, width, height]| {
            PixelsRect::new((left, top).into(), (width, height).into())
        });
        let place = place.ok_or(dioxus::html::MountedError::NotSupported);
        Box::pin(std::future::ready(place))
    }
}

impl HasAnimationData for Ended {
    fn animation_name(&self) -> String {
        self.0.clone()
    }
    fn pseudo_element(&self) -> String {
        String::new()
    }
    fn elapsed_time(&self) -> f32 {
        0.0
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
}

impl HasVisibleData for Seen {
    fn is_intersecting(&self) -> dioxus::html::VisibleResult<bool> {
        Ok(self.0)
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
}

impl HasFocusData for Focused {
    fn as_any(&self) -> &dyn Any {
        self
    }
}

impl HasImageData for Broken {
    fn load_error(&self) -> bool {
        true
    }
    fn as_any(&self) -> &dyn Any {
        self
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
    fn convert_animation_data(&self, event: &PlatformEventData) -> AnimationData {
        read::<Ended>(event).into()
    }
    fn convert_visible_data(&self, event: &PlatformEventData) -> VisibleData {
        read::<Seen>(event).into()
    }
    fn convert_focus_data(&self, event: &PlatformEventData) -> FocusData {
        read::<Focused>(event).into()
    }
    fn convert_image_data(&self, event: &PlatformEventData) -> ImageData {
        read::<Broken>(event).into()
    }
    missing! {
        convert_cancel_data -> CancelData,
        convert_clipboard_data -> ClipboardData,
        convert_composition_data -> CompositionData,
        convert_drag_data -> DragData,
        convert_media_data -> MediaData,
        convert_pointer_data -> PointerData,
        convert_resize_data -> ResizeData,
        convert_scroll_data -> ScrollData,
        convert_selection_data -> SelectionData,
        convert_toggle_data -> ToggleData,
        convert_touch_data -> TouchData,
        convert_transition_data -> TransitionData,
        convert_wheel_data -> WheelData,
    }
}

/// Every test calls this, and the first one counts.
pub fn prepare() {
    static ONCE: Once = Once::new();
    ONCE.call_once(|| dioxus::html::set_event_converter(Box::new(Converter)));
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A page can look at the original event. What a stage can't know stays empty instead of failing.
    #[test]
    fn every_event_can_be_asked_for_everything() {
        let click = MouseData::from(Click::PLAIN);
        assert!(click.downcast::<Click>().is_some());
        let zero = [
            click.client_coordinates().to_tuple(),
            click.screen_coordinates().to_tuple(),
            click.page_coordinates().to_tuple(),
            click.element_coordinates().to_tuple(),
        ];
        assert_eq!(zero, [(0.0, 0.0); 4]);
        assert!(click.held_buttons().is_empty());

        let typed = FormData::from(Typed("a".into()));
        assert!(typed.downcast::<Typed>().is_some());
        assert!(typed.valid() && typed.values().is_empty() && typed.files().is_empty());

        let key = KeyboardData::from(Pressed(Key::Enter));
        assert!(key.downcast::<Pressed>().is_some());
        assert_eq!(key.code(), Code::Unidentified);
        assert_eq!(key.location(), Location::Standard);
        assert!(key.modifiers().is_empty());
        assert!(!key.is_auto_repeating() && !key.is_composing());

        let end = AnimationData::from(Ended("fade".into()));
        assert!(end.downcast::<Ended>().is_some());
        assert_eq!(
            (end.pseudo_element(), end.elapsed_time()),
            (String::new(), 0.0)
        );

        assert!(VisibleData::from(Seen(true)).downcast::<Seen>().is_some());
        assert!(FocusData::from(Focused).downcast::<Focused>().is_some());
        let broken = ImageData::from(Broken);
        assert!(broken.load_error() && broken.downcast::<Broken>().is_some());
        let arrived = MountedData::from(Arrived {
            name: String::new(),
            focus: Rc::default(),
            place: None,
        });
        assert!(arrived.downcast::<Arrived>().is_some());
    }
}
