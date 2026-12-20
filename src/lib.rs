#![allow(static_mut_refs)]

use chrono::NaiveDate;
use eframe::egui::{FontData, FontDefinitions, FontFamily};
use eframe::{self, egui};
use egui_extras;
use log::debug;
use pyo3::prelude::*;
use pyo3::{
    exceptions::{PyOSError, PyRuntimeError},
    types::PyAny,
};
use std::sync::{Arc, Mutex};
use std::{fs, ptr};
use std::time::Duration;

// state

static mut UI: *mut Vec<*mut egui::Ui> = ptr::null_mut();
static mut APP_MUTEX: Mutex<()> = Mutex::new(());

// messages

static APP_MUTEX_ERR: &'static str = "run_simple_native has been called on a separate thread";
static UI_PTR_NULL_ERR: &'static str = "UI ptr is null. This is likely to be a problem with pyegui";
static UI_STACK_ERR: &'static str = "UI stack is empty. This is likely to be a problem with pyegui";
static UI_CALL_OUTSIDE_UPDATE_FUNC: &'static str = "UI functions should be called only within update_fun and on the same thread. update_fun should only be called by run_simple_native";

// classes

#[pyclass(eq, eq_int)]
#[derive(PartialEq)]
#[repr(i32)]
pub enum CursorIcon {
    Default,
    NoCursor,
    ContextMenu,
    Help,
    PointingHand,
    Progress,
    Wait,
    Cell,
    Crosshair,
    Text,
    VerticalText,
    Alias,
    Copy,
    Move,
    NoDrop,
    NotAllowed,
    Grab,
    Grabbing,
    AllScroll,
    ResizeHorizontal,
    ResizeNeSw,
    ResizeNwSe,
    ResizeVertical,
    ResizeEast,
    ResizeSouthEast,
    ResizeSouth,
    ResizeSouthWest,
    ResizeWest,
    ResizeNorthWest,
    ResizeNorth,
    ResizeNorthEast,
    ResizeColumn,
    ResizeRow,
    ZoomIn,
    ZoomOut,
}

impl From<&CursorIcon> for egui::CursorIcon {
    fn from(cursor: &CursorIcon) -> Self {
        match cursor {
            CursorIcon::Default => Self::Default,
            CursorIcon::NoCursor => Self::None,
            CursorIcon::ContextMenu => Self::ContextMenu,
            CursorIcon::Help => Self::Help,
            CursorIcon::PointingHand => Self::PointingHand,
            CursorIcon::Progress => Self::Progress,
            CursorIcon::Wait => Self::Wait,
            CursorIcon::Cell => Self::Cell,
            CursorIcon::Crosshair => Self::Crosshair,
            CursorIcon::Text => Self::Text,
            CursorIcon::VerticalText => Self::VerticalText,
            CursorIcon::Alias => Self::Alias,
            CursorIcon::Copy => Self::Copy,
            CursorIcon::Move => Self::Move,
            CursorIcon::NoDrop => Self::NoDrop,
            CursorIcon::NotAllowed => Self::NotAllowed,
            CursorIcon::Grab => Self::Grab,
            CursorIcon::Grabbing => Self::Grabbing,
            CursorIcon::AllScroll => Self::AllScroll,
            CursorIcon::ResizeHorizontal => Self::ResizeHorizontal,
            CursorIcon::ResizeNeSw => Self::ResizeNeSw,
            CursorIcon::ResizeNwSe => Self::ResizeNwSe,
            CursorIcon::ResizeVertical => Self::ResizeVertical,
            CursorIcon::ResizeEast => Self::ResizeEast,
            CursorIcon::ResizeSouthEast => Self::ResizeSouthEast,
            CursorIcon::ResizeSouth => Self::ResizeSouth,
            CursorIcon::ResizeSouthWest => Self::ResizeSouthWest,
            CursorIcon::ResizeWest => Self::ResizeWest,
            CursorIcon::ResizeNorthWest => Self::ResizeNorthWest,
            CursorIcon::ResizeNorth => Self::ResizeNorth,
            CursorIcon::ResizeNorthEast => Self::ResizeNorthEast,
            CursorIcon::ResizeColumn => Self::ResizeColumn,
            CursorIcon::ResizeRow => Self::ResizeRow,
            CursorIcon::ZoomIn => Self::ZoomIn,
            CursorIcon::ZoomOut => Self::ZoomOut,
        }
    }
}

#[pyclass]
pub struct Pos2 {
    /// x() -> float
    #[pyo3(get, set)]
    x: f32,
    /// y() -> float
    #[pyo3(get, set)]
    y: f32,
}


#[pyclass(eq, eq_int)]
#[derive(PartialEq)]
#[repr(i32)]
pub enum Align {
    Min,
    Center,
    Max,
}


impl From<&Align> for egui::Align {
    fn from(align: &Align) -> Self {
        match align {
            Align::Min => Self::Min,
            Align::Center => Self::Center,
            Align::Max => Self::Max,
        }
    }
}

/// Context object that controls global aspects of your app
///
/// Usage::
///
///     def update_func(ctx):
///         ctx.set_light_theme
///         heading("Using light theme even if system's is dark")
///
///     run_native("My app", update_func)
#[pyclass]
struct Context(egui::Context);

#[pymethods]
impl Context {
    /// is_light_theme() -> bool
    ///
    /// True when theme is dark
    #[getter]
    fn is_light_theme(&self) -> bool {
        self.0.theme() == egui::Theme::Light
    }

    /// is_dark_theme() -> bool
    ///
    /// True when theme is dark
    #[getter]
    fn is_dark_theme(&self) -> bool {
        self.0.theme() == egui::Theme::Dark
    }

    /// set_light_theme() -> None
    ///
    /// Sets light theme. Default is system's
    #[pyo3(text_signature = "($self)")]
    fn set_light_theme(&self) {
        self.0.set_theme(egui::ThemePreference::Light);
    }

    /// set_dark_theme() -> None
    ///
    /// Sets dark theme. Default is system's
    #[pyo3(text_signature = "($self)")]
    fn set_dark_theme(&self) {
        self.0.set_theme(egui::ThemePreference::Dark);
    }

    /// set_system_theme() -> None
    ///
    /// Sets system's theme if it has been changed.
    #[pyo3(text_signature = "($self)")]
    fn set_system_theme(&self) {
        self.0.set_theme(egui::ThemePreference::System);
    }

    /// set_font(source: str) -> None
    ///
    /// Tell egui which fonts to use.
    ///
    /// The default egui fonts only support latin and cyrillic alphabets, but you can call this to install additional fonts that support e.g. Japanese characters.
    ///
    /// The new fonts will become active at the start of the next pass. This will overwrite the existing fonts.
    ///  
    /// Example::
    ///
    ///   def update_func(ctx):
    ///     ctx.set_font("NotoSansJP-VariableFont_wght.ttf")
    ///     heading("天気の子")
    #[pyo3(signature = (source: "str") -> "None")]
    fn set_font(&self, source: String) -> PyResult<()> {
        let buf = fs::read(&source).map_err(|e| {
            eprintln!("Cannot open '{}': {}", source, e.to_string());
            e
        })?;

        let mut fonts = FontDefinitions::default();
        fonts.font_data.insert(
            source.clone(),
            Arc::new(
                // .ttf and .otf supported
                FontData::from_owned(buf),
            ),
        );
        fonts
            .families
            .get_mut(&FontFamily::Monospace)
            .unwrap()
            .push(source.clone());

        fonts
            .families
            .get_mut(&FontFamily::Proportional)
            .unwrap()
            .insert(0, source);

        self.0.set_fonts(fonts);

        Ok(())
    }

    /// open_url(url: str) -> None
    ///
    /// Open an URL in a browser.
    #[pyo3(text_signature = "($self, url)")]
    fn open_url(&self, url: &str) {
        self.0.open_url(egui::OpenUrl::new_tab(url));
    }

    /// copy_text(text: str) -> None
    ///
    /// Copy the given text to the system clipboard.
    #[pyo3(text_signature = "($self, text)")]
    fn copy_text(&self, text: String) {
        self.0.copy_text(text);
    }

    /// request_repaint() -> None
    ///
    /// Call this if there is need to repaint the UI, i.e. if you are showing an animation.
    /// If this is called at least once in a frame, then there will be another frame right after this. Call as many times as you wish, only one repaint will be issued.
    #[pyo3(text_signature = "($self)")]
    fn request_repaint(&self) {
        self.0.request_repaint();
    }

    /// request_repaint_after(duration: datetime.timedelta) -> None
    ///
    /// Request repaint after at most the specified duration elapses.
    /// 
    /// The backend can chose to repaint sooner, for instance if some other code called this method with a lower duration, or if new events arrived.
    /// 
    /// The function can be multiple times, but only the smallest duration will be considered. So, if the function is called two times with 1 second and 2 seconds, egui will repaint after 1 second
    /// 
    /// This is primarily useful for applications who would like to save battery by avoiding wasted redraws when the app is not in focus. But sometimes the GUI of the app might become stale and outdated if it is not updated for too long.
    /// 
    /// Let’s say, something like a stopwatch widget that displays the time in seconds. You would waste resources repainting multiple times within the same second (when you have no input), just calculate the difference of duration between current time and next second change, and call this function, to make sure that you are displaying the latest updated time, but not wasting resources on needless repaints within the same second.
    /// 
    /// Quirk:
    /// Duration begins at the next frame. Let’s say for example that it’s a very inefficient app and takes 500 milliseconds per frame at 2 fps. The widget / user might want a repaint in next 500 milliseconds. Now, app takes 1000 ms per frame (1 fps) because the backend event timeout takes 500 milliseconds AFTER the vsync swap buffer. So, it’s not that we are requesting repaint within X duration. We are rather timing out during app idle time where we are not receiving any new input events.
    /// 
    /// This repaints the current viewport.
    #[pyo3(text_signature = "($self, duration)")]
    fn request_repaint_after(&self, duration: Duration) {
        self.0.request_repaint_after(duration);
    }

    /// set_cursor_icon(cursor_icon: CursorIcon) -> None
    ///
    /// Set the cursor icon.
    /// Possible values:
    ///
    /// Default
    ///
    /// None
    ///
    /// ContextMenu
    ///
    /// Help
    ///
    /// PointingHand
    ///
    /// Progress
    ///
    /// Wait
    ///
    /// Cell
    ///
    /// Crosshair
    ///
    /// Text
    ///
    /// VerticalText
    ///
    /// Alias
    ///
    /// Copy
    ///
    /// Move
    ///
    /// NoDrop
    ///
    /// NotAllowed
    ///
    /// Grab
    ///
    /// Grabbing
    ///
    /// AllScroll
    ///
    /// ResizeHorizontal
    ///
    /// ResizeNeSw
    ///
    /// ResizeNwSe
    ///
    /// ResizeVertical
    ///
    /// ResizeEast
    ///
    /// ResizeSouthEast
    ///
    /// ResizeSouth
    ///
    /// ResizeSouthWest
    ///
    /// ResizeWest
    ///
    /// ResizeNorthWest
    ///
    /// ResizeNorth
    ///
    /// ResizeNorthEast
    ///
    /// ResizeColumn
    ///
    /// ResizeRow
    ///
    /// ZoomIn
    ///
    /// ZoomOut
    #[pyo3(text_signature = "($self, cursor_icon)")]
    fn set_cursor_icon(&self, cursor_icon: &CursorIcon) {
        self.0
            .set_cursor_icon(egui::CursorIcon::from(cursor_icon))
    }

    /// pixels_per_point() -> float
    ///
    /// The number of physical pixels for each logical point.
    /// 
    /// This is calculated as zoom_factor * native_pixels_per_point
    #[getter]
    fn pixels_per_point(&self) -> f32 {
        self.0.pixels_per_point()
    }

    /// set_pixels_per_point(pixels_per_point: float) -> None
    ///
    /// Set the number of physical pixels for each logical point. Will become active at the start of the next pass.
    /// 
    /// This will actually translate to a call to set_zoom_factor.
    #[pyo3(text_signature = "($self, pixels_per_point)")]
    fn set_pixels_per_point(&self, pixels_per_point: f32) {
        self.0.set_pixels_per_point(pixels_per_point)
    }

    /// native_pixels_per_point() -> float | None
    ///
    /// The number of physical pixels for each logical point on this monitor.
    #[getter]
    fn native_pixels_per_point(&self) -> Option<f32> {
        self.0.native_pixels_per_point()
    }

    /// zoom_factor() -> float
    ///
    /// Global zoom factor of the UI.
    /// 
    /// This is used to calculate the pixels_per_point for the UI as pixels_per_point = zoom_factor * native_pixels_per_point.
    /// 
    /// The default is 1.0. Make larger to make everything larger.
    #[getter]
    fn zoom_factor(&self) -> f32 {
        self.0.zoom_factor()
    }

    /// set_zoom_factor(zoom_factor: float) -> None
    ///
    /// Sets zoom factor of the UI. Will become active at the start of the next pass.
    /// 
    /// Note that calling this will not update zoom_factor until the end of the pass.
    /// 
    /// This is used to calculate the pixels_per_point for the UI as pixels_per_point = zoom_fator * native_pixels_per_point.
    /// 
    /// The default is 1.0. Make larger to make everything larger.
    fn set_zoom_factor(&self, zoom_factor: f32) {
        self.0.set_zoom_factor(zoom_factor)
    }

    /// is_pointer_over_area() -> bool
    ///
    /// Is the pointer (mouse/touch) over any egui area?
    #[getter]
    fn is_pointer_over_area(&self) -> bool {
        self.0.is_pointer_over_area()
    }

    /// wants_pointer_input() -> bool
    ///
    /// True if egui is currently interested in the pointer (mouse or touch).
    /// 
    /// Could be the pointer is hovering over a crate::Window or the user is dragging a widget. If false, the pointer is outside of any egui area and so you may be interested in what it is doing (e.g. controlling your game). Returns false if a drag started outside of egui and then moved over an egui area.
    #[getter]
    fn wants_pointer_input(&self) -> bool {
        self.0.wants_pointer_input()
    }

    /// is_using_pointer() -> bool
    ///
    /// Is egui currently using the pointer position (e.g. dragging a slider)?
    /// 
    /// NOTE: this will return false if the pointer is just hovering over an egui area.
    #[getter]
    fn is_using_pointer(&self) -> bool {
        self.0.is_using_pointer()
    }

    /// wants_keyboard_input() -> bool
    ///
    /// If true, egui is currently listening on text input.
    #[getter]
    fn wants_keyboard_input(&self) -> bool {
        self.0.wants_keyboard_input()
    }

    /// is_context_menu_open() -> bool
    ///
    /// Is an egui context menu open?
    #[getter]
    fn is_context_menu_open(&self) -> bool {
        self.0.is_context_menu_open()
    }

    /// pointer_latest_pos() -> Pos2 | None
    ///
    /// Latest reported pointer position.
    /// 
    /// When tapping a touch screen, this will be None.
    ///
    /// Usage::
    ///     
    ///     pos = ctx.pointer_latest_pos()
    ///     print(pos.x, pos.y)
    #[getter]
    fn pointer_latest_pos(&self) -> Option<Pos2> {
        let p = self.0.pointer_latest_pos();

        Some(Pos2{
            x: p?.x,
            y: p?.y,
        })
    }


    /// pointer_hover_pos() -> Pos2 | None
    ///
    /// If it is a good idea to show a tooltip, where is pointer?
    ///
    /// Usage::
    ///     
    ///     pos = ctx.pointer_hover_pos()
    ///     print(pos.x, pos.y)
    #[getter]
    fn pointer_hover_pos(&self) -> Option<Pos2> {
        let p = self.0.pointer_latest_pos();

        Some(Pos2{
            x: p?.x,
            y: p?.y,
        })
    }

    /// pointer_interact_pos() -> Pos2 | None
    ///
    /// If you detect a click or drag and wants to know where it happened, use this.
    /// 
    /// Latest position of the mouse, but ignoring any crate::Event::PointerGone if there were interactions this pass. When tapping a touch screen, this will be the location of the touch.
    ///
    /// Usage::
    ///     
    ///     pos = ctx.pointer_interact_pos()
    ///     print(pos.x, pos.y)
    #[getter]
    fn pointer_interact_pos(&self) -> Option<Pos2> {
        let p = self.0.pointer_interact_pos();

        Some(Pos2{
            x: p?.x,
            y: p?.y,
        })
    }
}


/// Mouse button (or similar for touch input)
///
/// **Primary**
/// The primary mouse button is usually the left one.
/// 
/// **Secondary**
/// The secondary mouse button is usually the right one, and most often used for context menus or other optional things.
/// 
/// **Middle**
/// The tertiary mouse button is usually the middle mouse button (e.g. clicking the scroll wheel).
/// 
/// **Extra1**
/// The first extra mouse button on some mice. In web typically corresponds to the Browser back button.
/// 
/// **Extra2**
/// The second extra mouse button on some mice. In web typically corresponds to the Browser forward button.
#[pyclass(eq, eq_int)]
#[derive(PartialEq)]
#[repr(i32)]
pub enum PointerButton {
    Primary,
    Secondary,
    Middle,
    Extra1,
    Extra2,
}

impl Into<egui::PointerButton> for &PointerButton {
    fn into(self) -> egui::PointerButton {
        match self {
            PointerButton::Primary => egui::PointerButton::Primary,
            PointerButton::Secondary => egui::PointerButton::Secondary,
            PointerButton::Middle => egui::PointerButton::Middle,
            PointerButton::Extra1 => egui::PointerButton::Extra1,
            PointerButton::Extra2 => egui::PointerButton::Extra2,
        }
    }
}

/// Describes how a widget responds to interaction.
///
/// **Hover**
/// The widget responds to pointer hovering.
///
/// **Click**
/// The widget responds to clicks. Used by buttons, sliders, windows, and similar widgets.
///
/// **Drag**
/// The widget responds to dragging. Used by sliders, windows, scroll bars, and scroll areas.
///
/// **Focusable**
/// The widget can receive focus. Useful for interactive widgets and labels that should be
/// focusable for screen readers.
#[pyclass(eq, eq_int)]
#[derive(PartialEq)]
#[repr(i32)]
pub enum Sense {
    Hover,
    Click,
    Drag,
    Focusable,
}

impl From<&Sense> for egui::Sense {
    fn from(value: &Sense) -> Self {
        match value {
            Sense::Hover => egui::Sense::HOVER,
            Sense::Click => egui::Sense::CLICK,
            Sense::Drag => egui::Sense::DRAG,
            Sense::Focusable => egui::Sense::FOCUSABLE,
        }
    }
}

/// The result of adding a widget to a Ui.
/// 
/// A Response lets you know whether a widget is being hovered, clicked or dragged. It also lets you easily show a tooltip on hover.
/// 
/// Whenever something gets added to a Ui, a Response object is returned.
#[derive(Clone)]
#[pyclass]
struct Response(egui::Response);

#[pymethods]
impl Response {

    /// clicked() -> bool
    ///
    /// Returns true if this widget was clicked this frame by the primary button.
    /// 
    /// A click is registered when the mouse or touch is released within a certain amount of time and distance from when and where it was pressed.
    /// 
    /// This will also return true if the widget was clicked via accessibility integration, or if the widget had keyboard focus and the use pressed Space/Enter.
    /// 
    /// Note that the widget must be sensing clicks with Sense.click. button senses clicks; label does not.
    /// 
    /// You can use Response.interact to sense more things after adding a widget.
    #[getter]
    fn clicked(&self) -> bool {
        self.0.clicked()
    }
        
    /// clicked_by(button: PointerButton) -> bool
    ///
    /// Returns true if this widget was clicked this frame by the given mouse button.
    /// 
    /// This will NOT return true if the widget was “clicked” via some accessibility integration, or if the widget had keyboard focus and the user pressed Space/Enter. For that, use Response.clicked instead.
    /// 
    /// This will likewise ignore the press-and-hold action on touch screens. Use Response.secondary_clicked instead to also detect that.
    fn clicked_by(&self, button: &PointerButton) -> bool {
        self.0.clicked_by(button.into())
    }

    /// secondary_clicked() -> bool
    ///
    /// Returns true if this widget was clicked this frame by the secondary mouse button (e.g. the right mouse button).
    /// 
    /// This also returns true if the widget was pressed-and-held on a touch screen.
    #[getter]
    fn secondary_clicked(&self) -> bool {
        self.0.secondary_clicked()
    }

    /// long_touched() -> bool
    ///
    /// Was this long-pressed on a touch screen?
    /// 
    /// Usually you want to check Response.secondary_clicked instead.
    #[getter]
    fn long_touched(&self) -> bool {
        self.0.long_touched()
    }

    /// middle_clicked() -> bool
    ///
    /// Returns true if this widget was clicked this frame by the middle mouse button.
    #[getter]
    fn middle_clicked(&self) -> bool {
        self.0.middle_clicked()
    }

    /// double_clicked() -> bool
    ///
    /// Returns true if this widget was double-clicked this frame by the primary button.
    #[getter]
    fn double_clicked(&self) -> bool {
        self.0.double_clicked()
    }

    /// triple_clicked() -> bool
    ///
    /// Returns true if this widget was triple-clicked this frame by the primary button.
    #[getter]
    fn triple_clicked(&self) -> bool {
        self.0.triple_clicked()
    }

    /// double_clicked_by(button: PointerButton) -> bool
    ///
    /// Returns true if this widget was double-clicked this frame by the given button.
    fn double_clicked_by(&self, button: &PointerButton) -> bool {
        self.0.double_clicked_by(button.into())
    }

    /// triple_clicked_by(button: PointerButton) -> bool
    ///
    /// Returns true if this widget was triple-clicked this frame by the given button.
    fn triple_clicked_by(&self, button: &PointerButton) -> bool {
        self.0.triple_clicked_by(button.into())
    }

    /// clicked_elsewhere() -> bool
    ///
    /// true if there was a click outside the rect of this widget.
    /// 
    /// Clicks on widgets contained in this one counts as clicks inside this widget, so that clicking a button in an area will not be considered as clicking “elsewhere” from the area.
    #[getter]
    fn clicked_elsewhere(&self) -> bool {
        self.0.clicked_elsewhere()
    }

    /// enabled() -> bool
    ///
    /// Was the widget enabled? If false, there was no interaction attempted and the widget should be drawn in a gray disabled look.
    #[getter]
    fn enabled(&self) -> bool {
        self.0.enabled()
    }

    /// hovered() -> bool
    ///
    /// The pointer is hovering above this widget or the widget was clicked/tapped this frame.
    /// In contrast to Response.contains_pointer, this will be false whenever some other widget is being dragged. hovered is always false for disabled widgets.
    #[getter]
    fn hovered(&self) -> bool {
        self.0.hovered()
    }

    /// contains_pointer() -> bool
    ///
    /// Returns true if the pointer is contained by the response rect, and no other widget is covering it.
    /// 
    /// In contrast to Response.hovered, this can be true even if some other widget is being dragged. This means it is useful for styling things like drag-and-drop targets. contains_pointer can also be true for disabled widgets.
    #[getter]
    fn contains_pointer(&self) -> bool {
        self.0.contains_pointer()
    }

    /// has_focus() -> bool
    ///
    /// This widget has the keyboard focus (i.e. is receiving key presses).
    /// 
    /// This function only returns true if the UI as a whole (e.g. window) also has the keyboard focus. That makes this function suitable for style choices, e.g. a thicker border around focused widgets.
    #[getter]
    fn has_focus(&self) -> bool {
        self.0.has_focus()
    }

    /// gained_focus() -> bool
    ///
    /// True if this widget has keyboard focus this frame, but didn’t last frame.
    #[getter]
    fn gained_focus(&self) -> bool {
        self.0.gained_focus()
    }

    /// lost_focus() -> bool
    ///
    /// The widget had keyboard focus and lost it, either because the user pressed tab or clicked somewhere else, or (in case of a text_edit_singleline/text_edit_multiline) because the user pressed enter.
    #[getter]
    fn lost_focus(&self) -> bool {
        self.0.lost_focus()
    }


    /// request_focus() -> None
    ///
    /// Request that this widget get keyboard focus.
    fn request_focus(&self) {
        self.0.request_focus()
    }

    /// surrender_focus() -> None
    ///
    /// Surrender keyboard focus for this widget.
    fn surrender_focus(&self) {
        self.0.surrender_focus()
    }


    /// drag_started() -> bool
    ///
    /// Did a drag on this widget begin this frame?
    /// 
    /// This is only true if the widget sense drags. If the widget also senses clicks, this will only become true if the pointer has moved a bit.
    /// 
    /// This will only be true for a single frame.
    #[getter]
    fn drag_started(&self) -> bool {
        self.0.drag_started()
    }

    /// drag_started_by(button: PointerButton) -> bool
    ///
    /// Did a drag on this widget by the button begin this frame?
    /// 
    /// This is only true if the widget sense drags. If the widget also senses clicks, this will only become true if the pointer has moved a bit.
    /// 
    /// This will only be true for a single frame.
    fn drag_started_by(&self, button: &PointerButton) -> bool {
        self.0.drag_started_by(button.into())
    }

    /// dragged() -> bool
    ///
    /// The widget is being dragged.
    /// 
    /// To find out which button(s), use Response.dragged_by.
    /// 
    /// If the widget is only sensitive to drags, this is true as soon as the pointer presses down on it. If the widget also senses clicks, this won’t be true until the pointer has moved a bit, or the user has pressed down for long enough.
    /// 
    /// If you want to avoid the delay, use Response.is_pointer_button_down_on instead.
    /// 
    /// If the widget is NOT sensitive to drags, this will always be false. You can use Response.interact to sense more things after adding a widget.
    #[getter]
    fn dragged(&self) -> bool {
        self.0.dragged()
    }

    /// dragged_by(button: PointerButton) -> bool
    ///
    /// See Response.dragged.
    fn dragged_by(&self, button: &PointerButton) -> bool {
        self.0.dragged_by(button.into())
    }


    /// drag_stopped() -> bool
    ///
    /// The widget was being dragged, but now it has been released.
    #[getter]
    fn drag_stopped(&self) -> bool {
        self.0.drag_stopped()
    }

    /// drag_stopped_by(button: PointerButton) -> bool
    ///
    /// The widget was being dragged by the button, but now it has been released.
    fn drag_stopped_by(&self, button: &PointerButton) -> bool {
        self.0.drag_stopped_by(button.into())
    }

    /// drag_delta() -> Pos2
    ///
    /// If dragged, how many points were we dragged and in what direction?
    #[getter]
    fn drag_delta(&self) -> Pos2 {
        let p = self.0.drag_delta();
        Pos2{
            x: p.x,
            y: p.y,
        }
    }

    /// drag_motion() -> Pos2
    ///
    /// If dragged, how far did the mouse move? This will use raw mouse movement if provided by the integration, otherwise will fall back to Response.drag_delta Raw mouse movement is unaccelerated and unclamped by screen boundaries, and does not relate to any position on the screen. This may be useful in certain situations such as draggable values and 3D cameras, where screen position does not matter.
    #[getter]
    fn drag_motion(&self) -> Pos2 {
        let p = self.0.drag_motion();
        Pos2{
            x: p.x,
            y: p.y,
        }
    }

    /// dnd_set_drag_payload(payload: Any) -> None
    ///
    /// If the user started dragging this widget this frame, store the payload for drag-and-drop.
    fn dnd_set_drag_payload(&self, payload: Py<PyAny>) {
        self.0.dnd_set_drag_payload(payload)
    }

    /// dnd_hover_payload() -> Any | None
    ///
    /// Drag-and-Drop: Return what is being held over this widget, if any.
    /// 
    /// Only returns something if Response.contains_pointer is true, and the user is drag-dropping something of this type.
    fn dnd_hover_payload(&self) -> Option<Py<PyAny>> {
        self.0.dnd_hover_payload::<Py<PyAny>>().map(|v| Arc::<pyo3::Py<PyAny>>::into_inner(v))?
    }

    /// dnd_release_payload() -> Any | None
    ///
    /// Drag-and-Drop: Return what is being dropped onto this widget, if any.
    /// 
    /// Only returns something if Response.contains_pointer is true, the user is drag-dropping something of this type, and they released it this frame
    fn dnd_release_payload(&self) -> Option<Py<PyAny>> {
        self.0.dnd_release_payload::<Py<PyAny>>().map(|v| Arc::<pyo3::Py<PyAny>>::into_inner(v))?
    }


    /// interact_pointer_pos() -> Pos2 | None
    ///
    /// Where the pointer (mouse/touch) were when this widget was clicked or dragged.
    /// 
    /// None if the widget is not being interacted with.
    #[getter]
    fn interact_pointer_pos(&self) -> Option<Pos2> {
        let p = self.0.interact_pointer_pos()?;
        Some(Pos2{
            x: p.x,
            y: p.y,
        })
    }

    /// hover_pos() -> Pos2 | None
    ///
    /// If it is a good idea to show a tooltip, where is pointer?
    /// 
    /// None if the pointer is outside the response area.
    #[getter]
    fn hover_pos(&self) -> Option<Pos2> {
        let p = self.0.hover_pos()?;
        Some(Pos2{
            x: p.x,
            y: p.y,
        })
    }

    /// is_pointer_button_down_on() -> bool
    ///
    /// Is the pointer button currently down on this widget?
    /// 
    /// This is true if the pointer is pressing down or dragging a widget, even when dragging outside the widget.
    /// 
    /// This could also be thought of as “is this widget being interacted with?”.
    #[getter]
    fn is_pointer_button_down_on(&self) -> bool {
        self.0.is_pointer_button_down_on()
    }

    /// changed() -> bool
    ///
    /// Was the underlying data changed?
    /// 
    /// e.g. the slider was dragged, text was entered in a text_edit_singleline/text_edit_multiline etc. Always false for something like a Button.
    /// 
    /// Can sometimes be true even though the data didn’t changed (e.g. if the user entered a character and erased it the same frame).
    /// 
    /// This is not set if the view of the data was changed. For instance, moving the cursor in a text_edit_singleline/text_edit_multiline does not set this to true.
    /// 
    /// Note that this can be true even if the user did not interact with the widget, for instance if an existing slider value was clamped to the given range.
    #[getter]
    fn changed(&self) -> bool {
        self.0.changed()
    }


    /// mark_changed() -> None
    ///
    /// Report the data shown by this widget changed.
    /// 
    /// This must be called by widgets that represent some mutable data, e.g. checkboxes, sliders etc.
    /// 
    /// This should be called when the content changes, but not when the view does. So we call this when the text of a text_edit_singleline/text_edit_multiline, but not when the cursor changes.
    fn mark_changed(&mut self) {
        self.0.mark_changed()
    }

    /// on_hover_ui(update_func: Callable[[], None|Response]) -> Response
    ///
    /// Show this UI if the widget was hovered (i.e. a tooltip).
    /// 
    /// The text will not be visible if the widget is not enabled. For that, use Response.on_disabled_hover_ui instead.
    /// 
    /// If you call this multiple times the tooltips will stack underneath the previous ones.
    /// 
    /// The widget can contain interactive widgets, such as buttons and links. If so, it will stay open as the user moves their pointer over it. By default, the text of a tooltip is NOT selectable (i.e. interactive)
    #[pyo3(signature = (update_func: "Callable[[], None|Response]"))]
    fn on_hover_ui(&self, update_func: Bound<'_, PyAny>) -> Self {
        unsafe {
            Response(
                self.0.clone().on_hover_ui(|ui| {
                    let _ = run_nested_update_func(ui, update_func);
                })
            )
        }
    }

    /// on_disabled_hover_ui(update_func: Callable[[], None|Response]) -> Response
    ///
    /// Show this UI when hovering if the widget is disabled.
    #[pyo3(signature = (update_func: "Callable[[], None|Response]"))]
    fn on_disabled_hover_ui(&self, update_func: Bound<'_, PyAny>) -> Self {
        unsafe {
            Response(
                self.0.clone().on_disabled_hover_ui(|ui| {
                    let _ = run_nested_update_func(ui, update_func);
                })
            )
        }
    }

    /// on_hover_ui_at_pointer(update_func: Callable[[], None|Response]) -> Response
    ///
    /// Like on_hover_ui, but show the ui next to cursor.
    #[pyo3(signature = (update_func: "Callable[[], None|Response]"))]
    fn on_hover_ui_at_pointer(&self, update_func: Bound<'_, PyAny>) -> Self {
        unsafe {
            Response(
                self.0.clone().on_hover_ui_at_pointer(|ui| {
                    let _ = run_nested_update_func(ui, update_func);
                })
            )
        }
    }

    /// show_tooltip_ui(update_func: Callable[[], None|Response]) -> None
    ///
    /// Always show this tooltip, even if disabled and the user isn’t hovering it.
    /// 
    /// This can be used to give attention to a widget during a tutorial.
    #[pyo3(signature = (update_func: "Callable[[], None|Response]"))]
    fn show_tooltip_ui(&self, update_func: Bound<'_, PyAny>) {
        unsafe {
            self.0.clone().show_tooltip_ui(|ui| {
                let _ = run_nested_update_func(ui, update_func);
            })
        }
    }

    /// show_tooltip_text(text: str) -> None
    ///
    /// Always show this tooltip, even if disabled and the user isn’t hovering it.
    /// 
    /// This can be used to give attention to a widget during a tutorial.
    fn show_tooltip_text(&self, text: &str) {
        self.0.clone().show_tooltip_text(text)
    }

    /// is_tooltip_open() -> bool
    ///
    /// Was the tooltip open last frame?
    #[getter]
    fn is_tooltip_open(&self) -> bool {
        self.0.is_tooltip_open()
    }

    /// on_hover_text_at_pointer(text: str) -> Response
    ///
    /// Like on_hover_text, but show the text next to cursor.
    fn on_hover_text_at_pointer(&self, text: &str) -> Self {
        Response(
            self.0.clone().on_hover_text_at_pointer(text)
        )
    }

    /// on_hover_text(text: str) -> Response
    ///
    /// Show this text if the widget was hovered (i.e. a tooltip).
    /// 
    /// The text will not be visible if the widget is not enabled. For that, use Response.on_disabled_hover_text instead.
    /// 
    /// If you call this multiple times the tooltips will stack underneath the previous ones.
    fn on_hover_text(&self, text: &str) -> Self {
        Response(
            self.0.clone().on_hover_text(text)
        )
    }

    /// highlight() -> Response
    ///
    /// Highlight this widget, to make it look like it is hovered, even if it isn’t.
    /// 
    /// The highlight takes one frame to take effect if you call this after the widget has been fully rendered.
    fn highlight(&self) -> Self {
        Response(
            self.0.clone().highlight()
        )
    }

    /// on_disabled_hover_text(text: str) -> Response
    ///
    /// Show this text when hovering if the widget is disabled.
    fn on_disabled_hover_text(&self, text: &str) -> Self {
        Response(
            self.0.clone().on_disabled_hover_text(text)
        )
    }

    /// on_hover_cursor(cursor: CursorIcon) -> Response
    ///
    /// When hovered, use this icon for the mouse cursor.
    fn on_hover_cursor(&self, cursor: &CursorIcon) -> Self {
        Response(
            self.0.clone().on_hover_cursor(cursor.into())
        )
    }

    /// on_hover_and_drag_cursor(cursor: CursorIcon) -> Response
    ///
    /// When hovered or dragged, use this icon for the mouse cursor.
    fn on_hover_and_drag_cursor(&self, cursor: &CursorIcon) -> Self {
        Response(
            self.0.clone().on_hover_and_drag_cursor(cursor.into())
        )
    }

    /// interact(sense: Sense) -> Response
    ///
    /// Sense more interactions (e.g. sense clicks on a Response returned from a label).
    /// 
    /// The interaction will occur on the same plane as the original widget, i.e. if the response was from a widget behind button, the interaction will also be behind that button. egui gives priority to the last added widget (the one on top gets clicked first).
    /// 
    /// Using this method on a Response that is the result of calling union on multiple Responses is undefined behavior.
    fn interact(&self, sense: &Sense) -> Self {
        Response(
            self.0.clone().interact(sense.into())
        )
    }

    /// scroll_to_me(align: Align | None) -> None
    ///
    /// Adjust the scroll position until this UI becomes visible.
    /// 
    /// If align is Align.TOP it means “put the top of the rect at the top of the scroll area”, etc. If align is None, it’ll scroll enough to bring the UI into view.
    fn scroll_to_me(&self, align: Option<&Align>) {
        self.0.clone().scroll_to_me(align.map(|v| v.into()));
    }

    /// context_menu(update_func: Callable[[], None|Response]) -> Response | None
    ///
    /// Response to secondary clicks (right-clicks) by showing the given menu.
    /// 
    /// Make sure the widget senses clicks
    #[pyo3(signature = (update_func: "Callable[[], None|Response]"))]
    fn context_menu(&self, update_func: Bound<'_, PyAny>) -> Option<Self> {
        unsafe {
            self.0.clone().context_menu(|ui| {
                let _ = run_nested_update_func(ui, update_func);
            }).map(|v| Response(v.response))
        }
    }

    /// context_menu_opened() -> bool
    ///
    /// Returns whether a context menu is currently open for this widget.
    /// 
    /// See Response.context_menu.
    #[getter]
    fn context_menu_opened(&self) -> bool {
        self.0.context_menu_opened()
    }
}

/// The response from collapsing().
#[pyclass]
struct CollapsingResponse {

    /// header_response() -> Response
    ///
    /// Response of the actual clickable header.
    #[pyo3(get)]
    header_response: Response,

    /// body_response() -> Optional<Response>
    ///
    /// None iff collapsed
    #[pyo3(get)]
    body_response: Option<Response>,

    /// openness() -> float
    ///
    /// 0.0 if fully closed, 1.0 if fully open, and something in-between while animating.
    #[pyo3(get)]
    openness: f32,
}

#[pymethods]
impl CollapsingResponse {

    /// fully_closed() -> bool
    ///
    /// Was the collapsing() fully closed (and not being animated)?
    #[getter]
    fn fully_closed(&self) -> bool {
        self.openness <= 0.0
    }

    /// fully_open() -> bool
    ///
    /// Was the collapsing() fully open (and not being animated)?
    #[getter]
    fn fully_open(&self) -> bool {
        self.openness >= 1.0
    }
}

/// __init__(value: str) -> Str
/// Str stores string value that can be referenced
///
/// Usage::
///
///     data = Str("")
///     
///     def update_func():
///         heading(f"Value of the data is {data.value}")
///         if button_clicked("Add :)"):
///             data.value += ":) "
#[pyclass]
struct Str {
    /// value() -> str
    #[pyo3(get, set)]
    value: String,
}

#[pymethods]
impl Str {

    #[new]
    fn new(value: String) -> Self {
        Str { value }
    }
}

/// __init__(value: bool) -> Bool
/// Bool stores a boolean value that can be referenced
///
/// Usage::
///
///     data = Bool(False)
///     
///     def update_func():
///         heading(f"Value of the data is {data.value}")
///         # button will be shown only if the checkbox is checked
///         if data.value and button_clicked("set to False"):
///             # hiding the button
///             data.value = False
///         checkbox(data, "Check me")
#[pyclass]
struct Bool {
    /// value() -> bool
    #[pyo3(get, set)]
    value: bool,
}

#[pymethods]
impl Bool {
    #[new]
    fn new(value: bool) -> Self {
        Bool { value }
    }
}

/// __init__(value: int) -> Int
/// Int stores integer value that can be referenced
///
/// Usage::
///
///     data = Int(69)
///     
///     def update_func():
///         heading(f"Value of the data is {data.value}")
///         if button_clicked("Increment"):
///             data.value += 1
#[pyclass]
struct Int {
    /// value() -> int
    #[pyo3(get, set)]
    value: i32,
}

#[pymethods]
impl Int {
    #[new]
    fn new(value: i32) -> Self {
        Int { value }
    }
}

/// __init__(value: float) -> Float
/// Float stores float value that can be referenced
///
/// Usage::
///
///     data = Float(69.0)
///     
///     def update_func():
///         heading(f"Value of the data is {data.value}")
///         if button_clicked("Increment"):
///             # what can go wrong?
///             data.value += 0.1
#[pyclass]
struct Float {
    /// value() -> float
    #[pyo3(get, set)]
    value: f32,
}

#[pymethods]
impl Float {
    #[new]
    fn new(value: f32) -> Self {
        Float { value }
    }
}

/// __init__(r: float, g: float, b: float) -> RGB
/// Rgb color picker
///
/// Usage::
///
///     color_rgb = RGB(69, 69, 69)
///     color_edit_button_rgb(color_rgb)
#[pyclass]
struct RGB {
    /// r() -> float
    #[pyo3(get, set)]
    r: f32,
    /// g() -> float
    #[pyo3(get, set)]
    g: f32,
    #[pyo3(get, set)]
    /// b() -> float
    b: f32,
}

#[pymethods]
impl RGB {
    #[new]
    fn new(r: f32, g: f32, b: f32) -> Self {
        RGB { r, g, b }
    }
}

/// __init__(value: datetime.date) -> Date
/// Date picker
///
/// Usage::
///
///     date = Date(datetime.datetime.now())
///     date_picker_button(date)
#[pyclass]
struct Date {
    /// value() -> datetime.date
    #[pyo3(get, set)]
    value: NaiveDate,
}

#[pymethods]
impl Date {
    #[new]
    fn new(value: NaiveDate) -> Self {
        Date { value }
    }
}

/// Values of this enum are used in Layout
#[pyclass(eq, eq_int)]
#[derive(PartialEq)]
#[repr(i32)]
pub enum LayoutType {
    Horizontal,
    HorizontalCentered,
    HorizontalTop,
    HorizontalWrapped,
    Vertical,
    VerticalCentered,
    VerticalCenteredJustified,
    CenteredAndJustified,
}

/// __init__(layout: LayoutType) -> Layout
/// Layout class can be used to specify layout of widgets that go after with statement.
///
/// Usage::
///
///     with Layout(LayoutType.VerticalCentered):
///        heading("This widget will be horizontally centered")
///
/// Layout types:
///
/// **Horizontal**
///
/// Start a ui with horizontal layout.
///
/// Elements will be centered on the Y axis, i.e. adjusted up and down to lie in the center of the horizontal layout. Centering is almost always what you want if you are planning to mix widgets or use different types of text.
///
/// If you don’t want the contents to be centered, use HorizontalTop instead.
///
/// **HorizontalCentered**
///
/// Like Horizontal, but allocates the full vertical height and then centers elements vertically.
///
/// **HorizontalTop**
///
/// Like Horizontal, but aligns content with top.
///
/// **HorizontalWrapped**
///
/// Start a ui with horizontal layout that wraps to a new row when it reaches the right edge.
///
/// Elements will be centered on the Y axis, i.e. adjusted up and down to lie in the center of the horizontal layout. Centering is almost always what you want if you are planning to mix widgets or use different types of text.
///
/// **Vertical**
///
/// Start a ui with vertical layout. Widgets will be left-justified.
///
/// **VerticalCentered**
///
/// Start a ui with vertical layout. Widgets will be horizontally centered.
///
/// **VerticalCenteredJustified**
///
/// Start a ui with vertical layout. Widgets will be horizontally centered and justified (fill full width).
///
/// **CenteredAndJustified**
///
/// This will make the next added widget centered and justified in the available space.
///
/// Only one child widget is allowed!
#[pyclass]
struct Layout {
    ui: egui::Ui,
}

#[pymethods]
impl Layout {
    #[new]
    fn __new__(layout_type: &LayoutType) -> PyResult<Self> {
        unsafe {
            let parent_ui = current_ui(&UI)?;

            // build layout based on scope type
            let layout = match layout_type {
                LayoutType::HorizontalCentered => egui::Layout::left_to_right(egui::Align::Center)
                    .with_cross_align(egui::Align::Center),
                LayoutType::Horizontal => egui::Layout::left_to_right(egui::Align::Center)
                    .with_main_wrap(false)
                    .with_cross_align(egui::Align::Min),
                LayoutType::HorizontalTop => egui::Layout::left_to_right(egui::Align::Center)
                    .with_cross_align(egui::Align::Min),
                LayoutType::HorizontalWrapped => egui::Layout::left_to_right(egui::Align::Center)
                    .with_main_wrap(false)
                    .with_cross_align(egui::Align::Min),
                LayoutType::Vertical => egui::Layout::top_down(egui::Align::Min),
                LayoutType::VerticalCentered => egui::Layout::top_down(egui::Align::Center),
                LayoutType::VerticalCenteredJustified => {
                    egui::Layout::top_down(egui::Align::Center).with_cross_justify(true)
                }
                LayoutType::CenteredAndJustified => {
                    egui::Layout::centered_and_justified(egui::Direction::TopDown)
                }
            };

            let ui = parent_ui.new_child(egui::UiBuilder::new().layout(layout));

            Ok(Self { ui })
        }
    }

    fn __enter__(&mut self) -> PyResult<()> {
        unsafe {
            let ui_stack = ui_stack(&UI)?;

            ui_stack.push(&raw mut self.ui);
            Ok(())
        }
    }

    fn __exit__(
        &self,
        _exception_type: Bound<'_, PyAny>,
        _exception_value: Bound<'_, PyAny>,
        _exception_traceback: Bound<'_, PyAny>,
    ) -> PyResult<()> {
        unsafe {
            let ui_stack = ui_stack(&UI)?;

            let child_ui = ui_stack
                .pop()
                .ok_or(PyRuntimeError::new_err(UI_CALL_OUTSIDE_UPDATE_FUNC))?
                .as_mut()
                .ok_or(PyRuntimeError::new_err(UI_PTR_NULL_ERR))?;

            let parent_ui = ui_stack
                .last()
                .ok_or(PyRuntimeError::new_err(UI_CALL_OUTSIDE_UPDATE_FUNC))?
                .as_mut()
                .ok_or(PyRuntimeError::new_err(UI_PTR_NULL_ERR))?;

            parent_ui.advance_cursor_after_rect(child_ui.min_rect());

            Ok(())
        }
    }
}

/// __init__() -> Scope
/// Create a scope for the contents.
/// You can use this to temporarily change the Style of a sub-region
///
/// Usage::
///
///     with Scope():
///        set_opacity(0.5)
///        heading("hi")
///        heading("there")
///
///     heading("normal opacity")
#[pyclass]
struct Scope {
    ui: egui::Ui,
}

#[pymethods]
impl Scope {
    #[new]
    fn __new__() -> PyResult<Self> {
        unsafe {
            let parent_ui = current_ui(&UI)?;
            let ui = parent_ui.new_child(egui::UiBuilder::new());
            Ok(Self { ui })
        }
    }

    fn __enter__(&mut self) -> PyResult<()> {
        unsafe {
            let ui_stack = ui_stack(&UI)?;

            ui_stack.push(&raw mut self.ui);
            Ok(())
        }
    }

    fn __exit__(
        &self,
        _exception_type: Bound<'_, PyAny>,
        _exception_value: Bound<'_, PyAny>,
        _exception_traceback: Bound<'_, PyAny>,
    ) -> PyResult<()> {
        unsafe {
            let ui_stack = ui_stack(&UI)?;

            let child_ui = ui_stack
                .pop()
                .ok_or(PyRuntimeError::new_err(UI_CALL_OUTSIDE_UPDATE_FUNC))?
                .as_mut()
                .ok_or(PyRuntimeError::new_err(UI_PTR_NULL_ERR))?;

            let parent_ui = ui_stack
                .last()
                .ok_or(PyRuntimeError::new_err(UI_CALL_OUTSIDE_UPDATE_FUNC))?
                .as_mut()
                .ok_or(PyRuntimeError::new_err(UI_PTR_NULL_ERR))?;

            parent_ui.advance_cursor_after_rect(child_ui.min_rect());

            Ok(())
        }
    }
}

/// __init__() -> Group
/// Visually groups the contents together.
///
/// Usage::
///
///     with Group():
///        heading("hi")
///        heading("there")
#[pyclass]
struct Group {
    prepared: egui::frame::Prepared,
}

#[pymethods]
impl Group {
    #[new]
    fn __new__() -> PyResult<Self> {
        unsafe {
            let parent_ui = current_ui(&UI)?;

            let frame = egui::Frame::group(&parent_ui.style());
            let prepared = frame.begin(parent_ui);

            Ok(Self { prepared })
        }
    }

    fn __enter__(&mut self) -> PyResult<()> {
        unsafe {
            let ui_stack = ui_stack(&UI)?;

            ui_stack.push(&raw mut self.prepared.content_ui);
            Ok(())
        }
    }

    fn __exit__(
        &self,
        _exception_type: Bound<'_, PyAny>,
        _exception_value: Bound<'_, PyAny>,
        _exception_traceback: Bound<'_, PyAny>,
    ) -> PyResult<()> {
        unsafe {
            let ui_stack = ui_stack(&UI)?;

            let _ = ui_stack
                .pop()
                .ok_or(PyRuntimeError::new_err(UI_CALL_OUTSIDE_UPDATE_FUNC))?;

            let mut parent_ui = ui_stack
                .last()
                .ok_or(PyRuntimeError::new_err(UI_CALL_OUTSIDE_UPDATE_FUNC))?
                .as_mut()
                .ok_or(PyRuntimeError::new_err(UI_PTR_NULL_ERR))?;

            self.prepared.paint(&mut parent_ui);
            self.prepared.allocate_space(&mut parent_ui);
            // parent_ui.advance_cursor_after_rect(child_ui.min_rect());

            Ok(())
        }
    }
}

// Start function

struct PyeguiApp<'py> {
    update_func: Bound<'py, PyAny>,
}

impl eframe::App for PyeguiApp<'_> {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let ctx_r = Context(ctx.clone());

        unsafe {
            egui::CentralPanel::default().show(ctx, |ui| {
                debug!("Getting ui stack pointer");
                let ui_stack = UI.as_mut().expect(UI_PTR_NULL_ERR);

                debug!("Push UI");
                ui_stack.push(&raw mut *ui);

                debug!("Execute update_func");

                Python::attach(|py| {
                    if let Err(err) = self.update_func.call1((ctx_r,)) {
                        err.display(py);
                    }
                });

                debug!("Executed update_func");

                ui_stack.pop().expect(UI_STACK_ERR);

                debug!("Pop UI");
            });
        }
    }
}

/// run_native(app_name: str, update_func: Callable[[Context], None|Response], inner_height: int|None = None, inner_width: int|None = None, min_inner_height: int|None = None, min_inner_width: int|None = None, max_inner_height: int|None = None, max_inner_width: int|None = None, fullscreen: bool|None = None, maximized: bool|None = None, resizable: bool|None = None, transparent: bool|None = None, icon_path: str|None = None) -> None
///
/// Creates a window and runs update_func.
/// This is an entrypoint for your GUI application.
///
/// Args:
///     app_name (str): name displayed at the header bar
///
///     update_func (Callable[[Context], None|Response]): your function that draws UI
///
///     inner_height (int|None): the desired height of the window
///
///     inner_width (int|None): the desired width of the window
///
///     min_inner_height (int|None): min height of the window
///
///     min_inner_width (int|None): min width of the window
///
///     max_inner_height (int|None): max height of the window
///
///     max_inner_width (int|None): max width of the window
///
///     fullscreen (bool|None): whether to open app in fullscreen
///
///     maximized (bool|None): whether to open app maximized
///
///     resizable (bool|None): whether our app is resizable
///
///     transparent (bool|None): whether our app is transparent
///
///     icon_path (str|None): path to icon in rgba format
///
/// Examples::
///
///     name = Str("")
///     
///     def update_func(ctx):
///         heading(f"Hello, {name.value}!")
///         text_edit_singleline(name)
///         
///         if button_clicked("click me"):
///             print("clicked")
///     
///     run_native("My app", update_func)
///
#[pyfunction]
#[pyo3(signature = (
    app_name: "str",
    update_func: "Callable[[Context], None|Response]",
    inner_height: "int|None" = None,
    inner_width: "int|None" = None,
    min_inner_height: "int|None" = None,
    min_inner_width: "int|None" = None,
    max_inner_height: "int|None" = None,
    max_inner_width: "int|None" = None,
    fullscreen: "bool|None" = None,
    maximized: "bool|None" = None,
    resizable: "bool|None" = None,
    transparent: "bool|None" = None,
    icon_path: "str|None" = None,
))]
unsafe fn run_native(
    app_name: &str,
    update_func: Bound<'_, PyAny>,
    inner_height: Option<i32>,
    inner_width: Option<i32>,
    min_inner_height: Option<i32>,
    min_inner_width: Option<i32>,
    max_inner_height: Option<i32>,
    max_inner_width: Option<i32>,
    fullscreen: Option<bool>,
    maximized: Option<bool>,
    resizable: Option<bool>,
    transparent: Option<bool>,
    icon_path: Option<String>,
) -> PyResult<()> {
    // init() panics if a logger is already installed, e.g. on a second run_native call
    let _ = pyo3_log::try_init();
    debug!("Trying to get the app lock");
    // ensure thread safety
    let _lock = APP_MUTEX
        .try_lock()
        .map_err(|_| PyRuntimeError::new_err(APP_MUTEX_ERR))?;
    // init UI stack
    debug!("Initialzing UI stack");
    let mut ui_stack = Vec::with_capacity(32);
    UI = &raw mut *&mut ui_stack;

    // viewport options
    let mut viewport = egui::viewport::ViewportBuilder::default();

    if let (Some(height), Some(width)) = (inner_height, inner_width) {
        viewport = viewport.with_inner_size([width as f32, height as f32]);
    }

    if let (Some(height), Some(width)) = (min_inner_height, min_inner_width) {
        viewport = viewport.with_min_inner_size([width as f32, height as f32]);
    }

    if let (Some(height), Some(width)) = (max_inner_height, max_inner_width) {
        viewport = viewport.with_max_inner_size([width as f32, height as f32]);
    }

    if let Some(fullscreen) = fullscreen {
        viewport = viewport.with_fullscreen(fullscreen);
    }

    if let Some(maximized) = maximized {
        viewport = viewport.with_maximized(maximized);
    }

    if let Some(resizable) = resizable {
        viewport = viewport.with_resizable(resizable);
    }

    if let Some(transparent) = transparent {
        viewport = viewport.with_transparent(transparent);
    }

    if let Some(icon_path) = icon_path {
        let buf = fs::read(icon_path)?;
        let icon_data = eframe::icon_data::from_png_bytes(&buf)
            .map_err(|e| PyOSError::new_err(format!("Failed to decode png file: {}", e)))?;
        viewport = viewport.with_icon(icon_data);
    }

    let options = eframe::NativeOptions {
        viewport,
        ..eframe::NativeOptions::default()
    };
    debug!("Creating a window");
    // create a window
    let result = eframe::run_native(
        app_name,
        options,
        Box::new(|cc| {
            // This gives us image support:
            egui_extras::install_image_loaders(&cc.egui_ctx);

            Ok(Box::new(PyeguiApp {
                update_func: update_func,
            }))
        }),
    );

    match result {
        Ok(_) => Ok(()),
        Err(err) => Err(PyRuntimeError::new_err(format!(
            "Cannot create a window: {}",
            err.to_string()
        ))),
    }
}

// helpers

unsafe fn ui_stack(ui: &*mut Vec<*mut egui::Ui>) -> PyResult<&mut Vec<*mut egui::Ui>> {
    ui.as_mut()
        .ok_or(PyRuntimeError::new_err(UI_CALL_OUTSIDE_UPDATE_FUNC))
}

unsafe fn last_ui(ui_stack: &mut Vec<*mut egui::Ui>) -> PyResult<&mut egui::Ui> {
    let last_ui = ui_stack
        .last_mut()
        .ok_or(PyRuntimeError::new_err(UI_STACK_ERR))?;

    last_ui
        .as_mut()
        .ok_or(PyRuntimeError::new_err(UI_PTR_NULL_ERR))
}

unsafe fn current_ui(ui: &*mut Vec<*mut egui::Ui>) -> PyResult<&mut egui::Ui> {
    last_ui(ui_stack(ui)?)
}

unsafe fn run_nested_update_func(ui: &mut egui::Ui, update_fun: Bound<'_, PyAny>) -> PyResult<()> {
    let ui_stack = ui_stack(&UI).unwrap_unchecked();

    ui_stack.push(&raw mut *ui);

    if let Err(err) = update_fun.call0() {
        Python::attach(|py| {
            err.display(py);
        });
    }

    match ui_stack.pop() {
        Some(_) => Ok(()),
        None => Err(PyRuntimeError::new_err(UI_STACK_ERR)),
    }
}

// UI functions

/// heading(text: str) -> Response
///
/// Show large text
///
/// Example::
///
///     heading("hello")
#[pyfunction]
unsafe fn heading(text: &str) -> PyResult<Response> {
    let ui = current_ui(&UI)?;

    Ok(Response(ui.heading(text)))
}

/// monospace(text: str) -> Response
///
/// Show monospace (fixed width) text.
///
/// Example::
///
///     monospace("hello")
#[pyfunction]
unsafe fn monospace(text: &str) -> PyResult<Response> {
    let ui = current_ui(&UI)?;

    Ok(Response(ui.monospace(text)))
}

/// small(text: str) -> Response
///
/// Show small text.
///
/// Example::
///
///     small("hello")
#[pyfunction]
unsafe fn small(text: &str) -> PyResult<Response> {
    let ui = current_ui(&UI)?;

    Ok(Response(ui.small(text)))
}

/// strong(text: str) -> Response
///
/// Show text that stand out a bit (e.g. slightly brighter).
///
/// Example::
///
///     strong("hello")
#[pyfunction]
unsafe fn strong(text: &str) -> PyResult<Response> {
    let ui = current_ui(&UI)?;

    Ok(Response(ui.strong(text)))
}

/// weak(text: str) -> Response
///
/// Show text that is weaker (fainter color).
///
/// Example::
///
///     weak("hello")
#[pyfunction]
unsafe fn weak(text: &str) -> PyResult<Response> {
    let ui = current_ui(&UI)?;

    Ok(Response(ui.weak(text)))
}

/// label(text: str) -> Response
///
/// Show some text.
///
/// Example::
///
///     label("some text")
#[pyfunction]
unsafe fn label(text: &str) -> PyResult<Response> {
    let ui = current_ui(&UI)?;

    Ok(Response(ui.label(text)))
}

/// code(text: str) -> Response
///
/// Show text as monospace with a gray background.
///
/// Example::
///
///     code("print(42 + 27)")
#[pyfunction]
unsafe fn code(text: &str) -> PyResult<Response> {
    let ui = current_ui(&UI)?;

    Ok(Response(ui.code(text)))
}

/// code_editor(text: Str) -> Response
///
/// Show singleline text field and update the text
///
/// Example::
///
///     text = Str("print(42 + 27)")
///     # inside update func
///     code_editor(text)
#[pyfunction]
unsafe fn code_editor(text: &mut Str) -> PyResult<Response> {
    let ui = current_ui(&UI)?;

    Ok(Response(ui.code_editor(&mut text.value)))
}

/// text_edit_singleline(text: Str, hint_text: str|None = None) -> Response
///
/// Show singleline text field and update the text
///
/// Args:
///     text (Str): the text value to edit
///
///     hint_text (str|None): text shown when the field is empty
///
/// Example::
///
///     text = Str("editable")
///     # inside update func
///     text_edit_singleline(text, hint_text="hint me bro")
#[pyfunction]
#[pyo3(signature = (text, hint_text: "str|None" = None))]
unsafe fn text_edit_singleline(text: &mut Str, hint_text: Option<String>) -> PyResult<Response> {
    let ui = current_ui(&UI)?;

    let mut w = egui::TextEdit::singleline(&mut text.value);

    if let Some(hint_text) = hint_text {
        w = w.hint_text(hint_text);
    }

    Ok(Response(ui.add(w)))
}

/// text_edit_multiline(text: Str, hint_text: str|None = None) -> Response
///
/// Show multiline text field and update the text
///
/// Args:
///     text (Str): the text value to edit
///
///     hint_text (str|None): text shown when the field is empty
///
/// Example::
///
///     text = Str("editable")
///     # inside update func
///     text_edit_multiline(text, hint_text="hint")
#[pyfunction]
#[pyo3(signature = (text, hint_text: "str|None" = None))]
unsafe fn text_edit_multiline(text: &mut Str, hint_text: Option<String>) -> PyResult<Response> {
    let ui = current_ui(&UI)?;

    let mut w = egui::TextEdit::multiline(&mut text.value);

    if let Some(hint_text) = hint_text {
        w = w.hint_text(hint_text);
    }

    Ok(Response(ui.add(w)))
}

/// button_clicked(text: str) -> bool
///
/// Returns true if the button was clicked this frame
///
/// Example::
///
///     if button_clicked("click me"):
///       print("click me, my friend")
#[pyfunction]
unsafe fn button_clicked(text: &str) -> PyResult<bool> {
    let ui = current_ui(&UI)?;

    Ok(ui.button(text).clicked())
}

/// button(text: str) -> Response
///
/// Returns button Response
///
/// Example::
///
///     btn = button("Click me")
///
///     if button.clicked("click me"):
///       print("click me, my friend")
#[pyfunction]
unsafe fn button(text: &str) -> PyResult<Response> {
    let ui = current_ui(&UI)?;

    Ok(Response(ui.button(text)))
}

/// small_button_clicked(text: str) -> bool
///
/// Returns true if the small button was clicked this frame
///
/// Example::
///
///     if small_button_clicked("click me"):
///       print("click me, my friend")
#[pyfunction]
unsafe fn small_button_clicked(text: &str) -> PyResult<bool> {
    let ui = current_ui(&UI)?;

    Ok(ui.small_button(text).clicked())
}

/// small_button(text: str) -> Response
///
/// Returns button Response
///
/// Example::
///
///     btn = small_button("Click me")
///
///     if button.clicked("click me"):
///       print("click me, my friend")
#[pyfunction]
unsafe fn small_button(text: &str) -> PyResult<Response> {
    let ui = current_ui(&UI)?;

    Ok(Response(ui.small_button(text)))
}

/// horizontal(update_fun: Callable[[], None|Response]) -> Response
///
/// Start a ui with horizontal layout. After you have called this, the function registers the contents as any other widget.
///
/// Elements will be centered on the Y axis, i.e. adjusted up and down to lie in the center of the horizontal layout. The initial height is style.spacing.interact_size.y. Centering is almost always what you want if you are planning to mix widgets or use different types of text.
///
/// If you don’t want the contents to be centered, use horizontal_top instead.
///
/// Example::
///
///     def horizontal_update_func():
///       heading("I'm horizontal")
///     
///     horizontal(horizontal_update_func)
#[pyfunction]
#[pyo3(signature = (update_fun: "Callable[[], None|Response]"))]
unsafe fn horizontal(update_fun: Bound<'_, PyAny>) -> PyResult<Response> {
    Ok(Response(
        current_ui(&UI)?
            .horizontal(|ui| run_nested_update_func(ui, update_fun))
            .response
    ))
}

/// horizontal_centered(update_fun: Callable[[], None|Response]) -> Response
///
/// Like horizontal, but allocates the full vertical height and then centers elements vertically.
#[pyfunction]
#[pyo3(signature = (update_fun: "Callable[[], None|Response]"))]
unsafe fn horizontal_centered(update_fun: Bound<'_, PyAny>) -> PyResult<Response> {
    Ok(Response(
        current_ui(&UI)?
            .horizontal_centered(|ui| run_nested_update_func(ui, update_fun))
            .response
    ))
}
/// horizontal_top(update_fun: Callable[[], None|Response]) -> Response
///
/// Like horizontal, but aligns content with top.
#[pyfunction]
#[pyo3(signature = (update_fun: "Callable[[], None|Response]"))]
unsafe fn horizontal_top(update_fun: Bound<'_, PyAny>) -> PyResult<Response> {
    Ok(Response(
        current_ui(&UI)?
            .horizontal_top(|ui| run_nested_update_func(ui, update_fun))
            .response
    ))
}

/// horizontal_wrapped(update_fun: Callable[[], None|Response]) -> Response
///
/// Start a ui with horizontal layout that wraps to a new row when it reaches the right edge of the max_size. After you have called this, the function registers the contents as any other widget.
///
/// Elements will be centered on the Y axis, i.e. adjusted up and down to lie in the center of the horizontal layout. The initial height is style.spacing.interact_size.y. Centering is almost always what you want if you are planning to mix widgets or use different types of text.
#[pyfunction]
#[pyo3(signature = (update_fun: "Callable[[], None|Response]"))]
unsafe fn horizontal_wrapped(update_fun: Bound<'_, PyAny>) -> PyResult<Response> {
    Ok(Response(
        current_ui(&UI)?
            .horizontal_wrapped(|ui| run_nested_update_func(ui, update_fun))
            .response
    ))
}

/// vertical(update_fun: Callable[[], None|Response]) -> Response
///
/// Start a ui with vertical layout. Widgets will be left-justified.
#[pyfunction]
#[pyo3(signature = (update_fun: "Callable[[], None|Response]"))]
unsafe fn vertical(update_fun: Bound<'_, PyAny>) -> PyResult<Response> {
    Ok(Response(
        current_ui(&UI)?
            .vertical(|ui| run_nested_update_func(ui, update_fun))
            .response
    ))
}

/// vertical_centered(update_fun: Callable[[], None|Response]) -> Response
///
/// Start a ui with vertical layout. Widgets will be horizontally centered.
#[pyfunction]
#[pyo3(signature = (update_fun: "Callable[[], None|Response]"))]
unsafe fn vertical_centered(update_fun: Bound<'_, PyAny>) -> PyResult<Response> {
    Ok(Response(
        current_ui(&UI)?
            .vertical_centered(|ui| run_nested_update_func(ui, update_fun))
            .response
    ))
}

/// vertical_centered_justified(update_fun: Callable[[], None|Response]) -> Response
///
/// Start a ui with vertical layout. Widgets will be horizontally centered and justified (fill full width).
#[pyfunction]
#[pyo3(signature = (update_fun: "Callable[[], None|Response]"))]
unsafe fn vertical_centered_justified(update_fun: Bound<'_, PyAny>) -> PyResult<Response> {
    Ok(Response(
        current_ui(&UI)?
            .vertical_centered_justified(|ui| run_nested_update_func(ui, update_fun))
            .response
    ))
}

/// centered_and_justified(update_fun: Callable[[], None|Response]) -> Response
///
/// This will make the next added widget centered and justified in the available space.
///
/// Only one widget may be added inside update_func!
#[pyfunction]
#[pyo3(signature = (update_fun: "Callable[[], None|Response]"))]
unsafe fn centered_and_justified(update_fun: Bound<'_, PyAny>) -> PyResult<Response> {
    Ok(Response(
        current_ui(&UI)?
            .centered_and_justified(|ui| run_nested_update_func(ui, update_fun))
            .response
    ))
}

/// collapsing(heading: str, update_fun: Callable[[], None|Response]) -> CollapsingResponse
///
/// A CollapsingHeader that starts out collapsed.
///
/// Example::
///
///     def update_func():
///       heading("hi")
///     collapsing("collapsed", update_func)
#[pyfunction]
#[pyo3(signature = (heading, update_fun: "Callable[[], None|Response]"))]
unsafe fn collapsing(heading: &str, update_fun: Bound<'_, PyAny>) -> PyResult<CollapsingResponse> {
    let r = current_ui(&UI)?.collapsing(heading, |ui| run_nested_update_func(ui, update_fun));

    Ok(CollapsingResponse{
        header_response: Response(r.header_response),
        body_response: r.body_response.map(|v| Response(v)),
        openness: r.openness,
    })
}

/// indent(update_fun: Callable[[], None|Response]) -> Response
///
/// Create a child ui which is indented to the right.
/// Example::
///
///     def update_func():
///       heading("I'm indented")
///     indent(update_func)
#[pyfunction]
#[pyo3(signature = (update_fun: "Callable[[], None|Response]"))]
unsafe fn indent(update_fun: Bound<'_, PyAny>) -> PyResult<Response> {
    Ok(Response(
        current_ui(&UI)?
            .indent("your mom", |ui| run_nested_update_func(ui, update_fun))
            .response
    ))
}

/// group(update_fun: Callable[[], None|Response]) -> Response
///
/// Visually groups the contents together.
///
/// Example::
///
///     def update_func():
///       heading("hi")
///       heading("there")
///     
///     group(update_func)
#[pyfunction]
#[pyo3(signature = (update_fun: "Callable[[], None|Response]"))]
unsafe fn group(update_fun: Bound<'_, PyAny>) -> PyResult<Response> {
    Ok(Response(
        current_ui(&UI)?
            .group(|ui| run_nested_update_func(ui, update_fun))
            .response
    ))
}

/// scroll_area_vertical(update_fun: Callable[[], None|Response]) -> None
///
/// Create a vertical scroll area.
///
/// Example::
///
///     def update_func():
///       heading("hi")
///       heading("there")
///       # a lot of elements
///     
///     scroll_area_vertical(update_func)
#[pyfunction]
#[pyo3(signature = (update_fun: "Callable[[], None|Response]"))]
unsafe fn scroll_area_vertical(update_fun: Bound<'_, PyAny>) -> PyResult<()> {
    egui::ScrollArea::vertical().show(current_ui(&UI)?, |ui| run_nested_update_func(ui, update_fun)).inner
}


/// scroll_area_horizontal(update_fun: Callable[[], None|Response]) -> None
///
/// Create a horizontal scroll area.
///
/// Example::
///
///     def update_func():
///       heading("hi")
///       heading("there")
///       # a lot of elements
///     
///     scroll_area_horizontal(update_func)
#[pyfunction]
#[pyo3(signature = (update_fun: "Callable[[], None|Response]"))]
unsafe fn scroll_area_horizontal(update_fun: Bound<'_, PyAny>) -> PyResult<()> {
    egui::ScrollArea::horizontal().show(current_ui(&UI)?, |ui| run_nested_update_func(ui, update_fun)).inner
}

/// scope(update_fun: Callable[[], None|Response]) -> Response
///
/// Create a scoped child ui.
///
/// You can use this to temporarily change the Style of a sub-region.
///
/// Example::
///
///     def update_func():
///       heading("0.5 opacity")
///       set_opacity(0.5)
///     
///     heading("normal opacity")
///     scope(update_func)
#[pyfunction]
#[pyo3(signature = (update_fun: "Callable[[], None|Response]"))]
unsafe fn scope(update_fun: Bound<'_, PyAny>) -> PyResult<Response> {
    Ok(Response(
        current_ui(&UI)?
            .scope(|ui| run_nested_update_func(ui, update_fun))
            .response
    ))
}

/// slider_float(value: Float, min: float, max: float, text: str) -> Response
///
/// Control float with a slider.
///
/// Example::
///
///     data = Float(5)
///     # inside update_func
///     slider_float(data, 0, 50, "slide me")
#[pyfunction]
unsafe fn slider_float(value: &mut Float, min: f32, max: f32, text: &str) -> PyResult<Response> {
    let ui = current_ui(&UI)?;

    Ok(Response(
        ui.add(egui::Slider::new(&mut value.value, min..=max).text(text))
    ))
}

/// slider_int(value: Int, min: int, max: int, text: str) -> Response
///
/// Control int with a slider.
///
/// Example::
///
///     data = Int(5)
///     # inside update_func
///     slider_int(data, 0, 50, "slide me")
#[pyfunction]
unsafe fn slider_int(value: &mut Int, min: i32, max: i32, text: &str) -> PyResult<Response> {
    let ui = current_ui(&UI)?;

    Ok(Response(
        ui.add(
            egui::Slider::new(&mut value.value, min..=max)
                .text(text)
                .integer(),
        )
    ))
}

/// drag_float(value: Float, min: float, max: float, speed: float) -> Response
///
/// Control float by dragging the number.
///
/// Example::
///
///     data = Float(5)
///     # inside update_func
///     drag_float(data, 0, 50, 1.5)
#[pyfunction]
unsafe fn drag_float(value: &mut Float, min: f32, max: f32, speed: f32) -> PyResult<Response> {
    let ui = current_ui(&UI)?;

    Ok(Response(
        ui.add(
            egui::DragValue::new(&mut value.value)
                .speed(speed)
                .range(min..=max),
        )
    ))
}

/// drag_int(value: Int, min: int, max: int, speed: int) -> Response
///
/// Control int by dragging the number.
///
/// Example::
///
///     data = Int(5)
///     # inside update_func
///     drag_int(data, 0, 50, 1)
#[pyfunction]
unsafe fn drag_int(value: &mut Int, min: i32, max: i32, speed: i32) -> PyResult<Response> {
    let ui = current_ui(&UI)?;

    Ok(Response(
        ui.add(
            egui::DragValue::new(&mut value.value)
                .speed(speed)
                .range(min..=max),
        )
    ))
}

/// hyperlink(url: str) -> Response
///
/// A clickable hyperlink
///
/// Example::
///
///     hyperlink("https://github.com/emilk/egui")
#[pyfunction]
unsafe fn hyperlink(url: &str) -> PyResult<Response> {
    let ui = current_ui(&UI)?;

    Ok(Response(ui.hyperlink(url)))
}

/// hyperlink_to(label: str, url: str) -> Response
///
/// A clickable hyperlink with label
///
/// Example::
///
///     hyperlink_to("egui on GitHub", "https://www.github.com/emilk/egui/")
#[pyfunction]
unsafe fn hyperlink_to(label: &str, url: &str) -> PyResult<Response> {
    let ui = current_ui(&UI)?;

    Ok(Response(ui.hyperlink_to(label, url)))
}

/// link_clicked(label: str) -> bool
///
/// Clickable text, that looks like a hyperlink.
/// To link to a web page, use hyperlink or hyperlink_to.
///
/// Example::
///
///     if link_clicked("egui on GitHub"):
///       print("clicked on a fake link")
#[pyfunction]
unsafe fn link_clicked(label: &str) -> PyResult<bool> {
    let ui = current_ui(&UI)?;

    Ok(ui.link(label).clicked())
}

/// checkbox(checked: Bool, text: str) -> Response
///
/// Show a checkbox.
///
/// Example::
///
///     data = Bool(false)
///     # inside update_func
///     checkbox(data, "check me")
#[pyfunction]
unsafe fn checkbox(checked: &mut Bool, text: &str) -> PyResult<Response> {
    let ui = current_ui(&UI)?;

    Ok(Response(ui.checkbox(&mut checked.value, text)))
}

/// toggle_value(selected: Bool, text: str) -> Response
///
/// Acts like a checkbox, but looks like a selectable label.
///
/// Example::
///
///     data = Bool(false)
///     # inside update_func
///     toggle_value(data, "check me")
#[pyfunction]
unsafe fn toggle_value(selected: &mut Bool, text: &str) -> PyResult<Response> {
    let ui = current_ui(&UI)?;

    Ok(Response(ui.toggle_value(&mut selected.value, text)))
}

/// selectable_label(selected: bool, text: str) -> Response
///
/// Show a label which can be selected or not.
///
/// Example::
///
///     selectable_label(True, "checked")
#[pyfunction]
unsafe fn selectable_label(selected: bool, text: &str) -> PyResult<Response> {
    let ui = current_ui(&UI)?;

    Ok(Response(ui.selectable_label(selected, text)))
}

/// radio(selected: bool, text: str) -> Response
///
/// Show a RadioButton. Often you want to use radio_value instead.
///
/// Example::
///
///     data = Bool(false)
///     # inside update_func
///     toggle_value(data, "check me")
#[pyfunction]
unsafe fn radio(selected: bool, text: &str) -> PyResult<Response> {
    let ui = current_ui(&UI)?;

    Ok(Response(ui.radio(selected, text)))
}

/// radio_value(current_value: Int, alternative: int, text: str) -> Response
///
/// Show a radio button. It is selected if current_value == selected_value. If clicked, selected_value is assigned to current_value.
///
/// Example::
///
///     RED = 0
///     GREEN = 1
///     BLUE = 2
///     
///     c = Int(RED)
///     
///     radio_value(c, RED, "red")
///     radio_value(c, GREEN, "green")
///     radio_value(c, BLUE, "blue")
#[pyfunction]
unsafe fn radio_value(current_value: &mut Int, alternative: i32, text: &str) -> PyResult<Response> {
    let ui = current_ui(&UI)?;

    Ok(Response(ui.radio_value(&mut current_value.value, alternative, text)))
}

/// selectable_value(current_value: Int, alternative: int, text: str) -> Response
///
/// Show selectable text. It is selected if current_value == selected_value. If clicked, selected_value is assigned to current_value.
///
/// Example::
///
///     RED = 0
///     GREEN = 1
///     BLUE = 2
///     
///     c = Int(RED)
///     
///     selectable_value(c, RED, "red")
///     selectable_value(c, GREEN, "green")
///     selectable_value(c, BLUE, "blue")
#[pyfunction]
unsafe fn selectable_value(current_value: &mut Int, alternative: i32, text: &str) -> PyResult<Response> {
    let ui = current_ui(&UI)?;

    Ok(Response(ui.selectable_value(&mut current_value.value, alternative, text)))
}

/// combo_box(current_value: Int, alternatives: list[int], names: list[str], label: str) -> Response
///
/// Shows a combo box with values defined in "alternatives" and their corresponding names
/// defined in "names"
///
/// Returns Response if the combo box is closed.
///
/// Example::
///
///     RED = 0
///     GREEN = 1
///     BLUE = 2
///
///     data = Int(RED)
///
///     def update_func(a):
///         combo_box(data, [RED, GREEN, BLUE], ["red", "green", "blue"], "choose your fate")
#[pyfunction]
unsafe fn combo_box(
    current_value: &mut Int,
    alternatives: Vec<i32>,
    names: Vec<String>,
    label: &str,
) -> PyResult<Response> {
    let ui = current_ui(&UI)?;

    let r = egui::ComboBox::from_label(label)
        .selected_text(
            names
                .get(current_value.value.try_into().unwrap_or(0))
                .unwrap_or(&"Unknown".to_string()),
        )
        .show_ui(ui, |ui| {
            for i in 0..alternatives.len() {
                ui.selectable_value(
                    &mut current_value.value,
                    alternatives[i],
                    names.get(i).unwrap_or(&"Unknown".to_string()),
                );
            }
        });
    Ok(Response(r.response))
}

/// progress(value: float) -> Response
///
/// A simple progress bar.
/// value in the [0, 1] range, where 1 means “completed”.
///
/// Example::
///
///     progress(0.5)
#[pyfunction]
unsafe fn progress(value: f32) -> PyResult<Response> {
    let ui = current_ui(&UI)?;

    Ok(Response(ui.add(egui::widgets::ProgressBar::new(value).show_percentage())))
}

/// spinner() -> Response
///
/// A spinner widget used to indicate loading.
///
/// Example::
///
///     spinner()
#[pyfunction]
unsafe fn spinner() -> PyResult<Response> {
    let ui = current_ui(&UI)?;

    Ok(Response(ui.spinner()))
}

/// color_edit_button_rgb(rgb: RGB) -> Response
///
/// Shows a button with the given color. If the user clicks the button, a full color picker is shown.
///
/// Example::
///
///     color = RGB(69, 69, 69)
///     # inside udpate_func
///     color_edit_button_rgb(color)
///     heading(f"r:{color.r} g:{color.g} b:{color.b}")
#[pyfunction]
unsafe fn color_edit_button_rgb(rgb: &mut RGB) -> PyResult<Response> {
    let ui = current_ui(&UI)?;

    let mut tmp: [f32; 3] = [rgb.r, rgb.g, rgb.b];

    let r = ui.color_edit_button_rgb(&mut tmp);

    rgb.r = tmp[0];
    rgb.g = tmp[1];
    rgb.b = tmp[2];

    Ok(Response(r))
}

/// image(source: str, max_height: int|None = None, max_width: int|None = None) -> Response
///
/// Show an image available at the given uri.
///
/// Args:
///     source (str): uri of the image to show
///
///     max_height (int|None): maximum height of the image in pixels
///
///     max_width (int|None): maximum width of the image in pixels
///
/// Example::
///
///     image("https://picsum.photos/480")
///     image("file://assets/ferris.png", max_height = 50, max_width = 50)
#[pyfunction]
#[pyo3(signature = (source, max_height: "int|None" = None, max_width: "int|None" = None))]
unsafe fn image(source: &str, max_height: Option<i32>, max_width: Option<i32>) -> PyResult<Response> {
    let ui = current_ui(&UI)?;

    let mut img = egui::Image::new(source);

    if let Some(height) = max_height {
        img = img.max_height(height as f32);
    }
    if let Some(width) = max_width {
        img = img.max_width(width as f32);
    }
    Ok(Response(ui.add(img)))
}

/// image_and_text_clicked(source: str, text: str) -> bool
///
/// Creates a button with an image to the left of the text
///
/// Example::
///
///     if image_and_text_clicked("https://picsum.photos/480", "click me"):
///       print("clicked")
#[pyfunction]
unsafe fn image_and_text_clicked(source: &str, text: &str) -> PyResult<bool> {
    let ui = current_ui(&UI)?;

    Ok(ui.add(egui::Button::image_and_text(source, text)).clicked())
}

/// separator() -> Response
///
/// A visual separator. A horizontal or vertical line on layout.
///
/// Example::
///
///     separator()
#[pyfunction]
unsafe fn separator() -> PyResult<Response> {
    let ui = current_ui(&UI)?;

    Ok(Response(ui.separator()))
}

/// set_invisible() -> None
///
/// Calling set_invisible() will cause all further widgets to be invisible, yet still allocate space.
///
/// The widgets will not be interactive (set_invisible() implies disable()).
///
/// Once invisible, there is no way to make the Ui visible again.
///
/// Example::
///
///     set_invisible()
///     heading("this will not be visible")
#[pyfunction]
unsafe fn set_invisible() -> PyResult<()> {
    let ui = current_ui(&UI)?;

    Ok(ui.set_invisible())
}

/// disable() -> None
///
/// Calling disable() will cause the Ui to deny all future interaction and all the widgets will draw with a gray look.
///
/// Usually it is more convenient to use add_enabled.
///
/// Note that once disabled, there is no way to re-enable the Ui.
///
/// Example::
///
///     disable()
///     if button_clicked("you can't click me"):
///       pass
#[pyfunction]
unsafe fn disable() -> PyResult<()> {
    let ui = current_ui(&UI)?;

    Ok(ui.disable())
}

/// add_enabled(enabled: bool, update_fun: Callable[[], None|Response]) -> Response
///
/// Add a section that is possibly disabled, i.e. greyed out and non-interactive.
///
/// If you call add_enabled from within an already disabled Ui, the result will always be disabled, even if the enabled argument is true.
///
/// Example::
///
///     add_enabled(False, lambda: button_clicked("you can't click me"))
///     button_clicked("but you can click me")
#[pyfunction]
#[pyo3(signature = (enabled, update_fun: "Callable[[], None|Response]"))]
unsafe fn add_enabled(enabled: bool, update_fun: Bound<'_, PyAny>) -> PyResult<Response> {
    Ok(Response(
        current_ui(&UI)?
            .add_enabled_ui(enabled, |ui| run_nested_update_func(ui, update_fun))
            .response
    ))
}

/// set_opacity(opacity: float) -> None
///
/// Make the widget in this Ui semi-transparent.
///
/// opacity must be between 0.0 and 1.0, where 0.0 means fully transparent (i.e., invisible) and 1.0 means fully opaque.
/// Example::
///
///     set_opacity(0.5)
#[pyfunction]
unsafe fn set_opacity(opacity: f32) -> PyResult<()> {
    let ui = current_ui(&UI)?;

    Ok(ui.set_opacity(opacity))
}

/// multiply_opacity(opacity: float) -> None
///
/// Like set_opacity, but multiplies the given value with the current opacity.
///
/// Example::
///
///     multiply_opacity(0.5)
#[pyfunction]
unsafe fn multiply_opacity(opacity: f32) -> PyResult<()> {
    let ui = current_ui(&UI)?;

    ui.multiply_opacity(opacity);
    Ok(())
}


/// opacity() -> float
///
/// Read the current opacity of the underlying painter.
///
/// Example::
///
///     print(opacity())
#[pyfunction]
unsafe fn opacity() -> PyResult<f32> {
    let ui = current_ui(&UI)?;

    Ok(ui.opacity())
}

/// date_picker_button(selection: Date) -> Response
///
/// Shows a date, and will open a date picker popup when clicked.
///
/// Example::
///
///     date = Date(datetime.datetime.now())
///     # inside update_func
///     date_picker_button(date)
#[pyfunction]
unsafe fn date_picker_button(selection: &mut Date) -> PyResult<Response> {
    let ui = current_ui(&UI)?;

    Ok(Response(ui.add(egui_extras::DatePickerButton::new(&mut selection.value))))
}

/// add_space(amount: float) -> None
///
/// Add extra space before the next widget.
///
/// The direction is dependent on the layout.
/// Example::
///
///     add_space(5)
///     heading("I'm so spaced now")
#[pyfunction]
unsafe fn add_space(amount: f32) -> PyResult<()> {
    let ui = current_ui(&UI)?;

    Ok(ui.add_space(amount))
}


/// close_menu() -> None
///
/// Close the menu we are in (including submenus), if any.
///
/// Example::
///
///    def nested():
///        if button_clicked("submenu button"):
///            close_menu()
///    menu_image_button("https://github.githubassets.com/favicons/favicon.svg", nested)
#[pyfunction]
unsafe fn close_menu() -> PyResult<()> {
    let ui = current_ui(&UI)?;

    Ok(ui.close_menu())
}


/// menu_button(title: str, update_fun: Callable[[], None|Response]) -> Response
///
/// Create a menu button that when clicked will show the given menu.
/// 
/// If called from within a menu this will instead create a button for a sub-menu.
///
/// Example::
///
///     menu_button("Submenu", lambda: button_clicked("submenu button"))
#[pyfunction]
#[pyo3(signature = (title, update_fun: "Callable[[], None|Response]"))]
unsafe fn menu_button(title: &str, update_fun: Bound<'_, PyAny>) -> PyResult<Response> {
    Ok(Response(
        current_ui(&UI)?
            .menu_button(title, |ui| run_nested_update_func(ui, update_fun))
            .response
    ))
}


/// menu_image_button(image_path: str, update_fun: Callable[[], None|Response]) -> Response
///
///
/// Example::
///
///     menu_image_button("https://github.githubassets.com/favicons/favicon.svg", lambda: button_clicked("submenu button"))
#[pyfunction]
#[pyo3(signature = (image_path, update_fun: "Callable[[], None|Response]"))]
unsafe fn menu_image_button(image_path: &str, update_fun: Bound<'_, PyAny>) -> PyResult<Response> {
    let icon_data = egui::Image::new(image_path);

    Ok(Response(
        current_ui(&UI)?
            .menu_image_button(icon_data, |ui| run_nested_update_func(ui, update_fun))
            .response
    ))
}

/// menu_image_text_button(image_path: str, title: str, update_fun: Callable[[], None|Response]) -> Response
///
///
/// Example::
///
///     menu_image_text_button("https://github.githubassets.com/favicons/favicon.svg", "title", lambda: button_clicked("submenu button"))
#[pyfunction]
#[pyo3(signature = (image_path, title, update_fun: "Callable[[], None|Response]"))]
unsafe fn menu_image_text_button(image_path: &str, title: &str, update_fun: Bound<'_, PyAny>) -> PyResult<Response> {
    let icon_data = egui::Image::new(image_path);

    Ok(Response(
        current_ui(&UI)?
            .menu_image_text_button(icon_data, title, |ui| run_nested_update_func(ui, update_fun))
            .response
    ))
}


/// scroll_to_cursor(align: Align | None) -> None
///
///
/// Example::
///
///     scroll_to_cursor()
#[pyfunction]
#[pyo3(signature = (align: "Align|None" = None))]
unsafe fn scroll_to_cursor(align: Option<&Align>) -> PyResult<()> {
    match align {
        Some(a) => {
            dbg!(egui::Align::from(a));
            current_ui(&UI)?.scroll_to_cursor(Some(egui::Align::from(a)));
        },
        None => {
            current_ui(&UI)?.scroll_to_cursor(None);
        }
    }

    Ok(())
}

/// set_height(height: float) -> None
///
/// Set both the minimum and maximum height.
/// 
/// Example::
///
///     set_height(5)
///
#[pyfunction]
unsafe fn set_height(height: f32) -> PyResult<()> {
    let ui = current_ui(&UI)?;

    ui.set_height(height);
    Ok(())
}

/// set_max_height(height: float) -> None
///
/// Set the maximum height of the ui. You won’t be able to shrink it below the current minimum size.
/// 
/// Example::
///
///     set_max_height(5)
///
#[pyfunction]
unsafe fn set_max_height(height: f32) -> PyResult<()> {
    let ui = current_ui(&UI)?;

    ui.set_max_height(height);
    Ok(())
}

/// set_min_height(height: float) -> None
///
/// Set the minimum height of the ui. This can’t shrink the ui, only make it larger.
/// 
/// Example::
///
///     set_min_height(5)
///
#[pyfunction]
unsafe fn set_min_height(height: f32) -> PyResult<()> {
    let ui = current_ui(&UI)?;

    ui.set_min_height(height);
    Ok(())
}

/// set_width(width: float) -> None
///
/// Set both the minimum and maximum width.
/// 
/// Example::
///
///     set_width(500)
///
#[pyfunction]
unsafe fn set_width(width: f32) -> PyResult<()> {
    let ui = current_ui(&UI)?;

    ui.set_width(width);
    Ok(())
}

/// set_max_width(width: float) -> None
///
/// Set the maximum width of the ui. You won’t be able to shrink it below the current minimum size.
/// 
/// Example::
///
///     set_max_width(500)
///
#[pyfunction]
unsafe fn set_max_width(width: f32) -> PyResult<()> {
    let ui = current_ui(&UI)?;

    ui.set_max_width(width);
    Ok(())
}

/// set_min_width(width: float) -> None
///
/// Set the minimum width of the ui. This can’t shrink the ui, only make it larger.
/// 
/// Example::
///
///     set_min_width(500)
///
#[pyfunction]
unsafe fn set_min_width(width: f32) -> PyResult<()> {
    let ui = current_ui(&UI)?;

    ui.set_min_width(width);
    Ok(())
}

/// expand_to_include_x(x: float) -> None
///
/// Ensure we are big enough to contain the given x-coordinate. This is sometimes useful to expand a ui to stretch to a certain place.
/// 
/// Example::
///
///     expand_to_include_x(400)
///
#[pyfunction]
unsafe fn expand_to_include_x(x: f32) -> PyResult<()> {
    let ui = current_ui(&UI)?;

    ui.expand_to_include_x(x);
    Ok(())
}

/// expand_to_include_y(y: float) -> None
///
/// Ensure we are big enough to contain the given y-coordinate. This is sometimes useful to expand a ui to stretch to a certain place.
/// 
/// Example::
///
///     expand_to_include_y(400)
///
#[pyfunction]
unsafe fn expand_to_include_y(y: f32) -> PyResult<()> {
    let ui = current_ui(&UI)?;

    ui.expand_to_include_y(y);
    Ok(())
}

/// shrink_height_to_current() -> None
///
/// Helper: shrinks the max height to the current height, so further widgets will try not to be taller than previous widgets.
/// 
/// Example::
///
///     shrink_height_to_current()
///
#[pyfunction]
unsafe fn shrink_height_to_current() -> PyResult<()> {
    let ui = current_ui(&UI)?;

    ui.shrink_height_to_current();
    Ok(())
}

/// shrink_width_to_current() -> None
///
/// Helper: shrinks the max width to the current width, so further widgets will try not to be wider than previous widgets. Useful for normal vertical layouts.
/// 
/// Example::
///
///     shrink_width_to_current()
///
#[pyfunction]
unsafe fn shrink_width_to_current() -> PyResult<()> {
    let ui = current_ui(&UI)?;

    ui.shrink_width_to_current();
    Ok(())
}

/// contains_pointer() -> bool
///
/// Is the pointer (mouse/touch) above the current Ui?
/// 
/// Example::
///
///    with Group():
///        heading("text")
///        heading("text")
///
///        if contains_pointer():
///            heading("This text is shown when group is hovered")
///
#[pyfunction]
unsafe fn contains_pointer() -> PyResult<bool> {
    let ui = current_ui(&UI)?;

    Ok(ui.ui_contains_pointer())
}

#[pymodule]
mod pyegui {
    #[pymodule_export]
    use super::Str;
    #[pymodule_export]
    use super::Bool;
    #[pymodule_export]
    use super::Int;
    #[pymodule_export]
    use super::Float;
    #[pymodule_export]
    use super::RGB;
    #[pymodule_export]
    use super::Date;
    #[pymodule_export]
    use super::Context;
    #[pymodule_export]
    use super::Layout;
    #[pymodule_export]
    use super::LayoutType;
    #[pymodule_export]
    use super::Scope;
    #[pymodule_export]
    use super::Group;
    #[pymodule_export]
    use super::CursorIcon;
    #[pymodule_export]
    use super::Pos2;
    #[pymodule_export]
    use super::Align;
    #[pymodule_export]
    use super::Response;
    #[pymodule_export]
    use super::CollapsingResponse;
    #[pymodule_export]
    use super::PointerButton;
    #[pymodule_export]
    use super::Sense;

    #[pymodule_export]
    use super::run_native;
    #[pymodule_export]
    use super::heading;
    #[pymodule_export]
    use super::monospace;
    #[pymodule_export]
    use super::small;
    #[pymodule_export]
    use super::strong;
    #[pymodule_export]
    use super::weak;
    #[pymodule_export]
    use super::label;
    #[pymodule_export]
    use super::code;
    #[pymodule_export]
    use super::code_editor;
    #[pymodule_export]
    use super::text_edit_singleline;
    #[pymodule_export]
    use super::text_edit_multiline;
    #[pymodule_export]
    use super::button_clicked;
    #[pymodule_export]
    use super::button;
    #[pymodule_export]
    use super::small_button_clicked;
    #[pymodule_export]
    use super::small_button;
    #[pymodule_export]
    use super::horizontal;
    #[pymodule_export]
    use super::horizontal_centered;
    #[pymodule_export]
    use super::horizontal_top;
    #[pymodule_export]
    use super::horizontal_wrapped;
    #[pymodule_export]
    use super::vertical;
    #[pymodule_export]
    use super::vertical_centered;
    #[pymodule_export]
    use super::vertical_centered_justified;
    #[pymodule_export]
    use super::centered_and_justified;
    #[pymodule_export]
    use super::collapsing;
    #[pymodule_export]
    use super::indent;
    #[pymodule_export]
    use super::group;
    #[pymodule_export]
    use super::scroll_area_vertical;
    #[pymodule_export]
    use super::scroll_area_horizontal;
    #[pymodule_export]
    use super::scope;
    #[pymodule_export]
    use super::slider_float;
    #[pymodule_export]
    use super::slider_int;
    #[pymodule_export]
    use super::drag_int;
    #[pymodule_export]
    use super::drag_float;
    #[pymodule_export]
    use super::hyperlink;
    #[pymodule_export]
    use super::hyperlink_to;
    #[pymodule_export]
    use super::link_clicked;
    #[pymodule_export]
    use super::checkbox;
    #[pymodule_export]
    use super::radio_value;
    #[pymodule_export]
    use super::radio;
    #[pymodule_export]
    use super::toggle_value;
    #[pymodule_export]
    use super::selectable_value;
    #[pymodule_export]
    use super::selectable_label;
    #[pymodule_export]
    use super::combo_box;
    #[pymodule_export]
    use super::progress;
    #[pymodule_export]
    use super::spinner;
    #[pymodule_export]
    use super::color_edit_button_rgb;
    #[pymodule_export]
    use crate::image;
    #[pymodule_export]
    use super::image_and_text_clicked;
    #[pymodule_export]
    use super::separator;
    #[pymodule_export]
    use super::set_invisible;
    #[pymodule_export]
    use super::disable;
    #[pymodule_export]
    use super::add_enabled;
    #[pymodule_export]
    use super::set_opacity;
    #[pymodule_export]
    use super::multiply_opacity;
    #[pymodule_export]
    use super::opacity;
    #[pymodule_export]
    use super::date_picker_button;
    #[pymodule_export]
    use super::add_space;
    #[pymodule_export]
    use super::close_menu;
    #[pymodule_export]
    use super::menu_button;
    #[pymodule_export]
    use super::menu_image_button;
    #[pymodule_export]
    use super::menu_image_text_button;
    #[pymodule_export]
    use super::scroll_to_cursor;
    #[pymodule_export]
    use super::set_height;
    #[pymodule_export]
    use super::set_max_height;
    #[pymodule_export]
    use super::set_min_height;
    #[pymodule_export]
    use super::set_width;
    #[pymodule_export]
    use super::set_max_width;
    #[pymodule_export]
    use super::set_min_width;
    #[pymodule_export]
    use super::expand_to_include_x;
    #[pymodule_export]
    use super::expand_to_include_y;
    #[pymodule_export]
    use super::shrink_height_to_current;
    #[pymodule_export]
    use super::shrink_width_to_current;
    #[pymodule_export]
    use super::contains_pointer;

}
