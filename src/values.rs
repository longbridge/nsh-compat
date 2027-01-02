//! What the platform receives for a view, written in the words apps use:
//! the `prop`, `style` and `listens` steps of the fixtures' scripts
//! (apps.rs) compare against it.
//!
//! The mount items carry the core's own types, which may change freely;
//! the scripts are frozen. So every key here is named as apps name it (the
//! JS prop or style key) and every value is written in a text form of the
//! JS vocabulary, one explicit line per key, never a Rust `Debug`. This
//! file's output is part of what the fixtures hold: change a key's form
//! only by adding a new key.
//!
//! Value forms:
//!
//! - numbers: decimal, at most 3 decimals, no trailing zeros (`8`, `0.5`,
//!   `-3`, `1.333`);
//! - colors: `#rrggbbaa`, lower case (`#ff0000ff`);
//! - booleans: `true` / `false`;
//! - strings and enumerations: as JS writes them (`button`, `box-none`);
//! - objects: their members as `name=value`, separated by spaces, in the
//!   order of their TS declaration; required members always, optional ones
//!   when set (not at their default); `{}` when none is;
//! - lists: their items separated by `, `;
//! - CSS-like values (`transform`, `boxShadow`, `filter`,
//!   `backgroundImage`, `transformOrigin`, `objectPosition`, timing
//!   functions): CSS's
//!   syntax with the numbers above, lengths without units, angles in
//!   `deg`, fractions in `%`.
//!
//! A key the view does not have (an optional prop not set, a style key of
//! another kind of view) is missing; a step naming a key that is missing
//! fails, `noprop` / `nostyle` pass when the key is missing or at the value
//! a view of its kind has with nothing set.

use std::{collections::BTreeMap, sync::Arc};

use nsh_core::{
    AccessibilityRole, AttributedText, BorderStyle, Checked, Color, DecorationStyle, EdgeInsets,
    EventKind, EventMask, Filter, Gradient, GradientKind, GradientSize, ImageOptions, ImageSource,
    InputConfig, KeyboardDismissMode, KeyboardTaps, Keyframes, ModalConfig, MountItem, NativeProps,
    ResizeMode, ResolvedTextStyle, ScreenConfig, ScrollBehavior, TextAlign, TextTransform,
    TransformKind, VideoProps, ViewKind, ViewProps, ViewStyle, WebProps, WebSource,
    element::PropEnum,
    geometry::{DefiniteLength, Percentage, Points, REM_SIZE},
};

/// The platforms whose props are written `<platform>.<name>` in scripts as
/// in a script's `covers` step; the platform receives them as `<name>`.
const PLATFORMS: &[&str] = &["ios.", "android.", "macos.", "desktop.", "web."];

/// The last mount item of each kind a view got: what the platform shows.
#[derive(Default, Clone)]
pub(crate) struct Mounted {
    kind: Option<ViewKind>,
    style: Option<Box<ViewStyle>>,
    props: Option<Box<ViewProps>>,
    events: EventMask,
    text: Option<Arc<AttributedText>>,
    image: Option<(Option<ImageSource>, ResizeMode, ImageOptions)>,
    scroll: Option<(bool, bool, KeyboardDismissMode)>,
    behavior: Option<Box<ScrollBehavior>>,
    refreshing: bool,
    input: Option<Box<InputConfig>>,
    value: Option<String>,
    screen: Option<Box<ScreenConfig>>,
    modal: Option<ModalConfig>,
    native: Option<NativeProps>,
    /// The interaction states the platform reports
    /// ([`MountItem::TrackStates`]; bits of `nsh_core::tailwind::state`).
    tracked: u16,
    /// A canvas's latest drawing ([`MountItem::Canvas`]), as
    /// [`Mounted::drawing`] writes it.
    drawing: Option<Arc<nsh_core::canvas::Drawing>>,
    /// The keys [`Later`] reads.
    later: Later,
}

impl Mounted {
    /// Takes in `item`, one addressed to this view.
    pub(crate) fn apply(&mut self, item: &MountItem) {
        match item {
            MountItem::Create { kind, .. } => {
                *self = Mounted {
                    kind: Some(*kind),
                    ..Mounted::default()
                }
            }
            MountItem::ViewStyle { style, .. } => self.style = Some(style.clone()),
            MountItem::ViewProps { props, .. } => self.props = Some(props.clone()),
            MountItem::AccessibilityLabel { label, .. } => {
                self.props.get_or_insert_default().accessibility.label = label.clone();
            }
            MountItem::Events { events, .. } => self.events = *events,
            MountItem::Text { text, .. } => self.text = Some(text.clone()),
            MountItem::Image {
                source,
                resize_mode,
                options,
                ..
            } => self.image = Some((source.clone(), *resize_mode, options.clone())),
            MountItem::ScrollConfig {
                horizontal,
                scrollbar_visible,
                keyboard_dismiss,
                ..
            } => self.scroll = Some((*horizontal, *scrollbar_visible, *keyboard_dismiss)),
            MountItem::ScrollBehavior { behavior, .. } => self.behavior = Some(behavior.clone()),
            MountItem::Refreshing { refreshing, .. } => self.refreshing = *refreshing,
            MountItem::Input { config, .. } => self.input = Some(config.clone()),
            MountItem::InputValue { text, .. } => self.value = Some(text.clone()),
            MountItem::ScreenConfig { config, .. } => self.screen = Some(config.clone()),
            MountItem::ModalConfig { config, .. } => self.modal = Some(config.to_owned()),
            MountItem::NativeProps { props, .. } => self.native = Some(props.clone()),
            MountItem::TrackStates { states, .. } => self.tracked = *states,
            MountItem::Canvas { drawing, .. } => self.drawing = Some(drawing.clone()),
            _ => {}
        }
        self.later.apply(item);
    }

    /// The view an item this module reads is addressed to.
    pub(crate) fn target(item: &MountItem) -> Option<nsh_core::NodeId> {
        Some(match item {
            MountItem::Create { id, .. }
            | MountItem::ViewStyle { id, .. }
            | MountItem::ViewProps { id, .. }
            | MountItem::AccessibilityLabel { id, .. }
            | MountItem::Events { id, .. }
            | MountItem::Text { id, .. }
            | MountItem::Image { id, .. }
            | MountItem::ScrollConfig { id, .. }
            | MountItem::ScrollBehavior { id, .. }
            | MountItem::Refreshing { id, .. }
            | MountItem::Input { id, .. }
            | MountItem::InputValue { id, .. }
            | MountItem::ScreenConfig { id, .. }
            | MountItem::ModalConfig { id, .. }
            | MountItem::NativeProps { id, .. }
            | MountItem::TrackStates { id, .. }
            | MountItem::Gestures { id, .. }
            | MountItem::StickyCells { id, .. }
            | MountItem::ScrollBy { id, .. }
            | MountItem::Command { id, .. }
            | MountItem::Canvas { id, .. } => *id,
            _ => return None,
        })
    }

    /// A view of the same kind that got nothing but its creation.
    pub(crate) fn blank(&self) -> Mounted {
        Mounted {
            kind: self.kind,
            ..Mounted::default()
        }
    }

    /// Whether the platform reports `event` (an `on…` prop) of the view.
    pub(crate) fn listens(&self, event: EventKind) -> bool {
        self.events.contains(event)
    }

    /// Whether the platform reports all the interaction states `states`
    /// (bits of `nsh_core::tailwind::state`) of the view.
    pub(crate) fn tracks(&self, states: u16) -> bool {
        self.tracked & states == states
    }

    /// The view's props, by JS name.
    pub(crate) fn props(&self) -> Out {
        let mut out = Out::new();
        let p = self.props.as_deref().cloned().unwrap_or_default();
        let a = &p.accessibility;
        out.put("hitSlop", insets(&p.hit_slop));
        if let Some(v) = p.long_press_delay {
            out.put("delayLongPress", num(v));
        }
        if let Some(r) = p.ripple {
            let mut o = Object::default();
            o.opt("color", r.color.map(color));
            o.flag("borderless", r.borderless);
            o.opt("radius", r.radius.map(num));
            o.flag("foreground", r.foreground);
            out.put("ripple", o.done());
        }
        if let Some(v) = a.accessible {
            out.put("accessible", v.to_string());
        }
        if let Some(v) = &a.label {
            out.put("accessibilityLabel", v.to_string());
        }
        if let Some(v) = &a.hint {
            out.put("accessibilityHint", v.to_string());
        }
        #[cfg(nsh_has_accessibility_description)]
        if let Some(v) = &a.description {
            out.put("accessibilityDescription", v.to_string());
        }
        out.put("role", role(a.role).into());
        let s = a.state;
        let mut o = Object::default();
        o.flag("disabled", s.disabled);
        o.flag("selected", s.selected);
        o.opt(
            "checked",
            s.checked.map(|c| {
                match c {
                    Checked::False => "false",
                    Checked::True => "true",
                    Checked::Mixed => "mixed",
                }
                .to_owned()
            }),
        );
        o.flag("busy", s.busy);
        o.opt("expanded", s.expanded.map(|e| e.to_string()));
        o.flag("hasPopup", s.has_popup);
        out.put("accessibilityState", o.done());
        if let Some(v) = &a.value {
            let mut o = Object::default();
            o.opt("min", v.min.map(num));
            o.opt("max", v.max.map(num));
            o.opt("now", v.now.map(num));
            o.opt("text", v.text.as_deref().map(str::to_owned));
            out.put("accessibilityValue", o.done());
        }
        out.put("accessibilityElementsHidden", a.hidden.to_string());
        out.put("accessibilityLiveRegion", a.live_region.js_name().into());
        out.put(
            "accessibilityActions",
            list(a.actions.iter().map(|d| match &d.label {
                Some(label) => format!("{}:{label}", d.name),
                None => d.name.to_string(),
            })),
        );
        if let Some(v) = &p.test_id {
            out.put("testID", v.to_string());
        }
        // `web={{ element }}`, read as `web.element`.
        #[cfg(nsh_has_web_element)]
        if let Some(v) = p.web_element {
            out.put("element", v.js_name().into());
        }
        if let Some(pan) = p.pan_activation {
            let mut o = Object::default();
            o.opt("activeOffsetX", pan.active_offset_x.map(num));
            o.opt("activeOffsetY", pan.active_offset_y.map(num));
            o.opt("failOffsetX", pan.fail_offset_x.map(num));
            o.opt("failOffsetY", pan.fail_offset_y.map(num));
            #[cfg(nsh_has_pan_edge)]
            o.opt("direction", pan.direction.map(|v| v.js_name().into()));
            #[cfg(nsh_has_pan_edge)]
            o.opt("edge", pan.edge.map(|v| v.js_name().into()));
            out.put("panActivation", o.done());
        }
        if let Some(v) = p.window_drag {
            out.put("windowDrag", v.to_string());
        }
        #[cfg(nsh_has_window_controls)]
        if let Some(v) = p.window_control {
            out.put("windowControl", v.js_name().into());
        }
        #[cfg(nsh_has_window_controls)]
        if let Some(v) = p.window_resize {
            out.put("windowResize", v.js_name().into());
        }
        if let Some(v) = p.focusable {
            out.put("focusable", v.to_string());
        }
        if p.selectable_view {
            out.put("selectableView", "true".into());
        }
        let style = self.style.as_deref().cloned().unwrap_or_default();
        out.put("elevation", num(style.elevation));
        out.put("backdropMaterial", style.backdrop_material.name().into());
        #[cfg(nsh_has_macos_backdrop)]
        if let Some(backdrop) = style.macos_backdrop {
            let defaults = nsh_core::MacOsBackdrop::default();
            let mut value = Object::default();
            value.opt(
                "material",
                (backdrop.material != defaults.material)
                    .then(|| backdrop.material.js_name().to_owned()),
            );
            value.opt(
                "blending",
                (backdrop.blending != defaults.blending)
                    .then(|| backdrop.blending.js_name().to_owned()),
            );
            value.opt(
                "state",
                (backdrop.state != defaults.state).then(|| backdrop.state.js_name().to_owned()),
            );
            out.put("backdrop", value.done());
        }
        #[cfg(nsh_has_windows_backdrop)]
        if let Some(backdrop) = style.windows_backdrop {
            out.put(
                "windows.backdrop",
                format!("material={}", backdrop.material.js_name()),
            );
        }

        match self.kind {
            Some(ViewKind::Image) => {
                let (source, resize, options) = self.image.clone().unwrap_or_default();
                if let Some(s) = source {
                    out.put("src", s.uri.to_string());
                }
                out.put("resizeMode", resize.js_name().into());
                if let Some(s) = options.placeholder {
                    out.put("placeholder", s.uri.to_string());
                }
                out.put("blurRadius", num(options.blur_radius));
                if let Some(v) = options.fade_ms {
                    out.put("fadeDuration", num(v));
                }
            }
            Some(ViewKind::Scroll) => {
                let (horizontal, indicator, dismiss) =
                    self.scroll
                        .unwrap_or((false, true, KeyboardDismissMode::default()));
                out.put("horizontal", horizontal.to_string());
                out.put("scrollbar", indicator.to_string());
                out.put("keyboardDismissMode", dismiss.js_name().into());
                let b = self.behavior.as_deref().cloned().unwrap_or_default();
                out.put("pagingEnabled", b.paging.to_string());
                out.put("snapToInterval", num(b.snap_interval));
                out.put(
                    "snapToOffsets",
                    list(b.snap_offsets.iter().map(|o| num(*o))),
                );
                out.put("snapToAlignment", b.snap_alignment.js_name().into());
                out.put("decelerationRate", num(b.deceleration));
                out.put("scrollable", b.enabled.to_string());
                #[cfg(nsh_has_smooth_wheel)]
                {
                    out.put("smoothWheel", b.smooth_wheel.to_string());
                    out.put("wheelLineHeight", num(b.wheel_line_height));
                }
                #[cfg(nsh_has_wheel_momentum)]
                out.put("wheelMomentum", b.wheel_momentum.to_string());
                out.put("bounces", b.bounces.to_string());
                out.put("contentInset", insets(&b.content_inset));
                #[cfg(nsh_has_scrollbar_inset)]
                out.put("scrollbarInset", insets(&b.scrollbar_inset));
                #[cfg(nsh_has_fading_edge)]
                out.put("fadingEdgeLength", fading_edge(&b.fading_edge));
                out.put(
                    "keyboardShouldPersistTaps",
                    match b.keyboard_taps {
                        KeyboardTaps::Never => "never",
                        KeyboardTaps::Always => "always",
                        KeyboardTaps::Handled => "handled",
                    }
                    .into(),
                );
                out.put("disableIntervalMomentum", b.one_step.to_string());
                out.put("minimumZoomScale", num(b.min_zoom));
                out.put("maximumZoomScale", num(b.max_zoom));
                out.put("bouncesZoom", b.bounces_zoom.to_string());
                out.put("zoomable", b.pinch.to_string());
                out.put("centerContent", b.center_content.to_string());
                out.put("refreshing", self.refreshing.to_string());
                if let Some(h) = b.refresh_indicator {
                    let mut o = Object::default();
                    o.opt("height", Some(num(h)));
                    out.put("refreshIndicator", o.done());
                }
            }
            Some(ViewKind::Input) => {
                let c = self.input.as_deref().cloned().unwrap_or_default();
                if let Some(v) = &self.value {
                    out.put("value", v.clone());
                }
                out.put("placeholder", c.placeholder.clone());
                out.put("masked", c.secure.to_string());
                out.put("keyboardType", c.keyboard.js_name().into());
                out.put("keyboardAppearance", c.keyboard_appearance.js_name().into());
                out.put("returnKeyType", c.return_key.js_name().into());
                out.put("autoCapitalize", c.auto_capitalize.js_name().into());
                out.put("autoCorrect", c.auto_correct.to_string());
                #[cfg(nsh_has_spell_check)]
                if let Some(v) = c.spell_check {
                    out.put("spellCheck", v.to_string());
                }
                out.put("multiline", c.multiline.to_string());
                if let Some(v) = c.max_length {
                    out.put("maxLength", v.to_string());
                }
                out.put("readonly", (!c.editable).to_string());
                out.put("pasteBehavior", c.paste_behavior.js_name().into());
                #[cfg(nsh_has_paste_max_size)]
                if let Some(v) = c.paste_max_size {
                    out.put("pasteMaxSize", v.to_string());
                }
                if let Some(v) = c.submit_behavior {
                    out.put("submitBehavior", v.js_name().into());
                }
                out.put("autoFocus", c.auto_focus.to_string());
                #[cfg(nsh_has_select_text_on_focus)]
                out.put("selectTextOnFocus", c.select_text_on_focus.to_string());
                out.put("autoComplete", auto_fill(c.auto_fill).into());
                out.put("caret", (!c.caret_hidden).to_string());
                if let Some(v) = &c.accessory_id {
                    out.put("inputAccessoryViewID", v.to_string());
                }
                // Whether a mounted `InputAccessoryView` has the `nativeID`
                // it names.
                if c.accessory.is_some() {
                    out.put("inputAccessoryView", "true".into());
                }
            }
            Some(ViewKind::Screen) => {
                let c = self.screen.as_deref().cloned().unwrap_or_default();
                if let Some(v) = &c.title {
                    out.put("title", v.to_string());
                }
                out.put("headerVisible", c.header_visible.to_string());
                out.put("headerLargeTitle", c.large_title.to_string());
                out.put("headerTransparent", c.header_transparent.to_string());
                #[cfg(nsh_has_header_shadow_visible)]
                out.put("headerShadowVisible", c.header_shadow_visible.to_string());
                #[cfg(nsh_has_header_background_on_scroll)]
                out.put(
                    "headerBackgroundOnScroll",
                    c.header_background_on_scroll.to_string(),
                );
                #[cfg(nsh_has_header_title_align)]
                out.put("headerTitleAlign", c.title_align.js_name().into());
                let mut o = Object::default();
                o.opt("backgroundColor", c.background_color.map(color));
                o.opt("color", c.title_color.map(color));
                o.opt("tintColor", c.tint_color.map(color));
                out.put("headerStyle", o.done());
                if let Some(v) = &c.back_title {
                    out.put("headerBackTitle", v.to_string());
                }
                out.put("headerBackVisible", c.back_visible.to_string());
                out.put("popOnSwipe", c.gesture_enabled.to_string());
                out.put("popOnBack", (!c.prevent_back).to_string());
                out.put("animation", c.animation.js_name().into());
            }
            Some(ViewKind::Modal) => {
                let c = self.modal.as_ref().cloned().unwrap_or_default();
                out.put("animation", c.animation.js_name().into());
                out.put("presentation", c.presentation.js_name().into());
                out.put("statusBarTranslucent", c.status_bar_translucent.to_string());
                out.put(
                    "supportedOrientations",
                    list(
                        [
                            (ModalConfig::PORTRAIT, "portrait"),
                            (ModalConfig::PORTRAIT_UPSIDE_DOWN, "portrait-upside-down"),
                            (ModalConfig::LANDSCAPE_LEFT, "landscape-left"),
                            (ModalConfig::LANDSCAPE_RIGHT, "landscape-right"),
                        ]
                        .into_iter()
                        .filter(|(bit, _)| c.orientations & bit != 0)
                        .map(|(_, name)| name.to_owned()),
                    ),
                );
                out.put("closeOnEscape", c.close_on_escape.to_string());
                out.put(
                    "closeOnBackdropPress",
                    c.close_on_backdrop_press.to_string(),
                );
                out.put("closeOnSwipe", c.close_on_swipe.to_string());
            }
            Some(ViewKind::WebView) => {
                let w = match &self.native {
                    Some(NativeProps::WebView(w)) => (**w).clone(),
                    _ => WebProps::default(),
                };
                match &w.source {
                    WebSource::None => {}
                    WebSource::Uri(url) => out.put("src", url.to_string()),
                    WebSource::Html { html, base_url } => {
                        out.put("html", html.to_string());
                        if let Some(url) = base_url {
                            out.put("baseUrl", url.to_string());
                        }
                    }
                }
                if let Some(v) = &w.injected_js {
                    out.put("injectedJavaScript", v.to_string());
                }
                if let Some(v) = &w.injected_js_before {
                    out.put("injectedJavaScriptBeforeContentLoaded", v.to_string());
                }
                if let Some(v) = &w.user_agent {
                    out.put("userAgent", v.to_string());
                }
                out.put("scrollable", w.scrollable.to_string());
                out.put("javaScriptEnabled", w.javascript_enabled.to_string());
                out.put(
                    "allowsBackForwardNavigationGestures",
                    w.back_forward_gestures.to_string(),
                );
                out.put("incognito", w.incognito.to_string());
                // Its one written form (`scheme://host[:port]`).
                #[cfg(nsh_has_allow_origin)]
                if let Some(origin) = &w.allow_origin {
                    out.put("allowOrigin", origin.to_string());
                }
                #[cfg(nsh_has_webview_zoomable)]
                out.put("zoomable", w.zoomable.to_string());
            }
            Some(ViewKind::Video) => {
                let v = match &self.native {
                    Some(NativeProps::Video(v)) => (**v).clone(),
                    _ => VideoProps::default(),
                };
                if let Some(s) = &v.source {
                    out.put("src", s.to_string());
                }
                out.put("paused", v.paused.to_string());
                out.put("muted", v.muted.to_string());
                out.put("volume", num(v.volume));
                out.put("rate", num(v.rate));
                out.put("repeat", v.repeat.to_string());
                out.put("resizeMode", v.resize_mode.js_name().into());
                out.put("controls", v.controls.to_string());
                out.put("progressUpdateInterval", num(v.progress_interval_ms));
            }
            _ => {}
        }
        self.later.props(self.kind, &mut out);
        out
    }

    /// The view's style, by JS key. For text views, the text keys are those
    /// of the run at UTF-16 offset `at` (the first run by default).
    pub(crate) fn styles(&self, at: Option<u32>) -> Out {
        let mut out = Out::new();
        let p = self.props.as_deref().cloned().unwrap_or_default();
        out.put("pointerEvents", p.pointer_events.js_name().into());
        if let Some(ViewKind::Text) = self.kind {
            let text = self.text.as_deref().cloned().unwrap_or_default();
            out.put("numberOfLines", text.max_lines.to_string());
            out.put(
                "textOverflow",
                match text.ellipsize {
                    nsh_core::EllipsizeMode::Tail => "ellipsis",
                    nsh_core::EllipsizeMode::Head => "ellipsis-start",
                    nsh_core::EllipsizeMode::Middle => "ellipsis-middle",
                    nsh_core::EllipsizeMode::Clip => "clip",
                }
                .into(),
            );
            if let Some(v) = text.selectable {
                out.put("userSelect", if v { "text" } else { "none" }.into());
            }
        }
        let s = self.style.as_deref().cloned().unwrap_or_default();
        out.put("backgroundColor", color(s.background_color));
        out.put("borderRadius", num(s.border_radius));
        for (i, key) in [
            "borderTopLeftRadius",
            "borderTopRightRadius",
            "borderBottomRightRadius",
            "borderBottomLeftRadius",
        ]
        .into_iter()
        .enumerate()
        {
            out.put(
                key,
                num(s.corner_radius.to_array()[i].unwrap_or(s.border_radius)),
            );
        }
        out.put(
            "borderCurve",
            if s.continuous_corners {
                "continuous"
            } else {
                "circular"
            }
            .into(),
        );
        #[cfg(nsh_has_corner_shape)]
        {
            let shapes = s.corner_shape().to_array();
            out.put("cornerShape", corner_shapes(&s.corner_shape()));
            for (key, shape) in CORNER_SHAPE_KEYS.into_iter().zip(&shapes) {
                out.put(key, corner_shape(shape));
            }
        }
        let b = s.borders;
        let widths = b.widths.to_array();
        for (i, side) in ["Top", "Right", "Bottom", "Left"].into_iter().enumerate() {
            let (width, colour) = match side {
                "Top" => ("borderTopWidth", "borderTopColor"),
                "Right" => ("borderRightWidth", "borderRightColor"),
                "Bottom" => ("borderBottomWidth", "borderBottomColor"),
                _ => ("borderLeftWidth", "borderLeftColor"),
            };
            out.put(width, num(widths[i]));
            out.put(colour, color(b.colors[i]));
        }
        if widths.iter().all(|w| *w == widths[0]) {
            out.put("borderWidth", num(widths[0]));
        }
        if b.colors.iter().all(|c| *c == b.colors[0]) {
            out.put("borderColor", color(b.colors[0]));
        }
        out.put("borderStyle", border_style(b.style).into());
        out.put("opacity", num(s.opacity));
        out.put(
            "overflow",
            if s.overflow_hidden {
                "hidden"
            } else {
                "visible"
            }
            .into(),
        );
        out.put("transform", transform(&s));
        if let Some(c) = s.tint_color {
            out.put("tintColor", color(c));
        }
        #[cfg(nsh_has_accent_color)]
        if let Some(c) = s.accent_color {
            out.put("accentColor", color(c));
        }
        // An image's position travels with its source (`MountItem::Image`).
        if self.kind == Some(ViewKind::Image) {
            let (_, _, options) = self.image.clone().unwrap_or_default();
            out.put("objectPosition", object_position(options.position));
        }
        out.put(
            "transformOrigin",
            format!(
                "{} {} {}",
                definite(s.transform_origin.x),
                definite(s.transform_origin.y),
                num(s.transform_origin.z)
            ),
        );
        out.put(
            "backfaceVisibility",
            if s.backface_hidden {
                "hidden"
            } else {
                "visible"
            }
            .into(),
        );
        let effects = s.effects.as_deref().cloned().unwrap_or_default();
        out.put(
            "boxShadow",
            or_none(list(effects.box_shadows.iter().map(|b| {
                format!(
                    "{}{} {} {} {} {}",
                    if b.inset { "inset " } else { "" },
                    num(b.offset_x),
                    num(b.offset_y),
                    num(b.blur),
                    num(b.spread),
                    color(b.color)
                )
            }))),
        );
        out.put(
            "backgroundImage",
            or_none(list(effects.background_images.iter().map(gradient))),
        );
        out.put(
            "backgroundClip",
            if effects.background_clip_text {
                "text"
            } else {
                "border-box"
            }
            .into(),
        );
        out.put("filter", filters(&effects.filters));
        out.put("backdropFilter", filters(&effects.backdrop_filters));
        out.put("glassEffect", glass_effect(&s));
        #[cfg(nsh_has_glass_tint)]
        if let Some(tint) = s.glass_tint_color {
            out.put("glassTintColor", color(tint));
        }
        out.put(
            "maskImage",
            or_none(list(effects.mask_images.iter().map(gradient))),
        );
        #[cfg(nsh_has_clip_path)]
        out.put(
            "clipPath",
            effects.clip_path.as_ref().map_or("none".into(), clip_path),
        );
        out.put("mixBlendMode", s.blend_mode.name().into());
        out.put("outlineWidth", num(s.outline.width));
        out.put("outlineColor", color(s.outline.color));
        out.put("outlineStyle", border_style(s.outline.style).into());
        out.put("outlineOffset", num(s.outline.offset));
        out.put(
            "visibility",
            if s.hidden { "hidden" } else { "visible" }.into(),
        );
        out.put("cursor", s.cursor.name().into());
        if let Some(t) = s.transition {
            let p = t.properties;
            use nsh_core::TransitionProps as T;
            out.put(
                "transitionProperty",
                if p.0 == T::ALL {
                    "all".into()
                } else if p.0 == 0 {
                    "none".into()
                } else {
                    list(
                        [
                            (T::COLORS, "colors"),
                            (T::OPACITY, "opacity"),
                            (T::TRANSFORM, "transform"),
                            (T::SHADOW, "shadow"),
                            (T::SHAPE, "shape"),
                            #[cfg(nsh_has_clip_path)]
                            (T::CLIP_PATH, "clip-path"),
                        ]
                        .into_iter()
                        .filter(|(bit, _)| p.has(*bit))
                        .map(|(_, name)| name.to_owned()),
                    )
                },
            );
            out.put("transitionDuration", num(t.duration));
            out.put("transitionDelay", num(t.delay));
            out.put("transitionTimingFunction", bezier(t.easing));
        }
        if let Some(a) = s.animation {
            out.put(
                "animationName",
                match a.keyframes {
                    Keyframes::Spin => "spin",
                    Keyframes::Ping => "ping",
                    Keyframes::Pulse => "pulse",
                    Keyframes::Bounce => "bounce",
                }
                .into(),
            );
            out.put("animationDuration", num(a.duration));
            out.put("animationDelay", num(a.delay));
            out.put("animationTimingFunction", bezier(a.easing));
            out.put(
                "animationIterationCount",
                a.iterations
                    .map_or("infinite".to_owned(), |n| n.to_string()),
            );
            if let Some(hz) = a.frame_rate {
                out.put("animationFrameRate", num(hz));
            }
        }

        let (text, align) = match self.kind {
            Some(ViewKind::Text) => {
                let text = self.text.as_deref().cloned().unwrap_or_default();
                let run = match at {
                    Some(at) => text
                        .spans
                        .iter()
                        .find(|s| s.start <= at && at < s.end)
                        .map(|s| s.style),
                    None => text.spans.first().map(|s| s.style),
                };
                if let Some(shadow) = text.shadow {
                    out.put("textShadowColor", color(shadow.color));
                    out.put("textShadowOffset", size(shadow.offset_x, shadow.offset_y));
                    out.put("textShadowRadius", num(shadow.radius));
                }
                out.put(
                    "writingDirection",
                    match text.writing_direction {
                        None => "auto",
                        Some(true) => "rtl",
                        Some(false) => "ltr",
                    }
                    .into(),
                );
                if let Some(v) = text.selection_color {
                    out.put("selectionColor", color(v));
                }
                (run.unwrap_or_default(), text.align)
            }
            Some(ViewKind::Input) => {
                let c = self.input.as_deref().cloned().unwrap_or_default();
                if let Some(v) = c.placeholder_color {
                    out.put("placeholderColor", color(v));
                }
                if let Some(v) = c.selection_color {
                    out.put("selectionColor", color(v));
                }
                if let Some(v) = c.caret_color {
                    out.put("caretColor", color(v));
                }
                (c.style, c.align)
            }
            _ => return out,
        };
        text_style(&text, &mut out);
        out.put(
            "textAlign",
            match align {
                TextAlign::Auto => "auto",
                TextAlign::Left => "left",
                TextAlign::Center => "center",
                TextAlign::Right => "right",
                TextAlign::Justify => "justify",
            }
            .into(),
        );
        out
    }
}

/// The key a script's `name` reads: a platform's props are named with
/// their platform (`ios.keyboardAppearance`) or without, and a few keys
/// have a second JS name. Windows backdrop keeps its platform qualifier.
pub(crate) fn key(name: &str) -> &str {
    let name = PLATFORMS
        .iter()
        .find_map(|p| name.strip_prefix(p))
        .unwrap_or(name);
    match name {
        "textContentType" => "autoComplete",
        "experimental_backgroundImage" => "backgroundImage",
        other => other,
    }
}

fn text_style(t: &ResolvedTextStyle, out: &mut Out) {
    out.put("color", color(t.color));
    out.put("fontSize", num(t.font_size));
    out.put("fontWeight", t.font_weight.to_string());
    out.put("lineHeight", num(t.line_height));
    if let Some(family) = t.font_family {
        out.put("fontFamily", family.name().to_string());
    }
    out.put(
        "fontStyle",
        if t.italic { "italic" } else { "normal" }.into(),
    );
    out.put("letterSpacing", num(t.letter_spacing));
    let d = t.decoration;
    out.put(
        "textDecorationLine",
        match (d.underline, d.line_through) {
            (false, false) => "none",
            (true, false) => "underline",
            (false, true) => "line-through",
            (true, true) => "underline line-through",
        }
        .into(),
    );
    if let Some(c) = t.decoration_color {
        out.put("textDecorationColor", color(c));
    }
    out.put(
        "textDecorationStyle",
        match t.decoration_style {
            DecorationStyle::Solid => "solid",
            DecorationStyle::Double => "double",
            DecorationStyle::Dotted => "dotted",
            DecorationStyle::Dashed => "dashed",
            DecorationStyle::Wavy => "wavy",
        }
        .into(),
    );
    if let Some(v) = t.decoration_thickness {
        out.put("textDecorationThickness", num(v));
    }
    if let Some(v) = t.underline_offset {
        out.put("textUnderlineOffset", num(v));
    }
    out.put(
        "textTransform",
        match t.transform {
            TextTransform::None => "none",
            TextTransform::Uppercase => "uppercase",
            TextTransform::Lowercase => "lowercase",
            TextTransform::Capitalize => "capitalize",
        }
        .into(),
    );
    let v = t.font_variant;
    use nsh_core::FontVariant as F;
    out.put(
        "fontVariant",
        list(
            [
                (F::SMALL_CAPS, "small-caps"),
                (F::OLDSTYLE_NUMS, "oldstyle-nums"),
                (F::LINING_NUMS, "lining-nums"),
                (F::TABULAR_NUMS, "tabular-nums"),
                (F::PROPORTIONAL_NUMS, "proportional-nums"),
            ]
            .into_iter()
            .filter(|(bit, _)| v.has(*bit))
            .map(|(_, name)| name.to_owned()),
        ),
    );
    out.put(
        "fontFeatureSettings",
        t.font_feature_settings.css().to_string(),
    );
    #[cfg(nsh_has_font_variations)]
    out.put(
        "fontVariationSettings",
        t.font_variation_settings.css().to_string(),
    );
}

/// Values by key.
pub(crate) type Out = BTreeMap<&'static str, String>;

trait Put {
    fn put(&mut self, key: &'static str, value: String);
}

impl Put for Out {
    fn put(&mut self, key: &'static str, value: String) {
        self.insert(key, value);
    }
}

/// An object's members, as [the module](self) writes objects.
#[derive(Default)]
struct Object(Vec<String>);

impl Object {
    fn opt(&mut self, name: &str, value: Option<String>) {
        if let Some(v) = value {
            self.0.push(format!("{name}={v}"));
        }
    }

    fn flag(&mut self, name: &str, value: bool) {
        if value {
            self.0.push(format!("{name}=true"));
        }
    }

    fn done(self) -> String {
        if self.0.is_empty() {
            "{}".into()
        } else {
            self.0.join(" ")
        }
    }
}

/// What `num` writes: a bare number, or a length in points.
pub(crate) trait Num {
    fn value(self) -> f32;
}

impl Num for f32 {
    fn value(self) -> f32 {
        self
    }
}

impl Num for Points {
    fn value(self) -> f32 {
        self.0
    }
}

/// `objectPosition` as CSS's edges with offsets, which write every
/// position: `left 50% top 0%`, `right 10 bottom 20%`.
fn object_position(p: nsh_core::ObjectPosition) -> String {
    let axis = |a: nsh_core::PositionAxis, start: &str, end: &str| {
        let v = match a.offset {
            DefiniteLength::Absolute(v) => num(v.to_points(REM_SIZE)),
            DefiniteLength::Fraction(f) => format!("{}%", num(f.0 * 100.0)),
        };
        format!("{} {v}", if a.from_end { end } else { start })
    };
    format!(
        "{} {}",
        axis(p.x, "left", "right"),
        axis(p.y, "top", "bottom")
    )
}

/// A number with at most 3 decimals, without trailing zeros.
pub(crate) fn num(v: impl Num) -> String {
    let v = v.value();
    let r = (v as f64 * 1000.0).round() / 1000.0;
    // `-0` reads as `0`.
    let r = if r == 0.0 { 0.0 } else { r };
    format!("{r}")
}

/// `#rrggbbaa`.
pub(crate) fn color(c: Color) -> String {
    format!("#{:08x}", c.0)
}

fn list(items: impl Iterator<Item = String>) -> String {
    items.collect::<Vec<_>>().join(", ")
}

fn or_none(s: String) -> String {
    if s.is_empty() { "none".into() } else { s }
}

fn glass_effect(s: &ViewStyle) -> String {
    #[cfg(nsh_has_glass_interactive)]
    if s.glass_effect != nsh_core::GlassEffect::None && s.glass_interactive {
        return format!("{} interactive", s.glass_effect.name());
    }
    s.glass_effect.name().into()
}

/// `clipPath`: an `inset()`, or `polygon(<fill rule>, <x> <y>, …)` with its
/// fill rule always written out.
#[cfg(nsh_has_clip_polygon)]
fn clip_path(c: &nsh_core::ClipPath) -> String {
    use nsh_core::{ClipPath, canvas::FillRule};
    match c {
        ClipPath::Inset(c) => clip_inset(c),
        ClipPath::Polygon {
            fill_rule, points, ..
        } => {
            let rule = match fill_rule {
                FillRule::NonZero => "nonzero",
                FillRule::EvenOdd => "evenodd",
            };
            let points = points.iter().map(|(f, o)| {
                format!(
                    "{} {}",
                    length_percentage(o.x, f.x),
                    length_percentage(o.y, f.y)
                )
            });
            format!("polygon({rule}, {})", list(points))
        }
        other => unreachable!("a clip path this checker does not know: {other:?}"),
    }
}

#[cfg(all(nsh_has_clip_path, not(nsh_has_clip_polygon)))]
fn clip_path(c: &nsh_core::ClipInset) -> String {
    clip_inset(c)
}

/// `inset(<top> <right> <bottom> <left> round <top-left> <top-right>
/// <bottom-right> <bottom-left>)`, every edge and corner written out.
#[cfg(nsh_has_clip_path)]
fn clip_inset(c: &nsh_core::ClipInset) -> String {
    let (o, f, r) = (c.offsets, c.fractions, c.radii);
    format!(
        "inset({} {} {} {} round {} {} {} {})",
        length_percentage(o.top, f.top),
        length_percentage(o.right, f.right),
        length_percentage(o.bottom, f.bottom),
        length_percentage(o.left, f.left),
        num(r.top_left),
        num(r.top_right),
        num(r.bottom_right),
        num(r.bottom_left),
    )
}

/// A length and a percentage added up: `calc(<length> + <percentage>)` when
/// it has both.
#[cfg(nsh_has_clip_path)]
fn length_percentage(points: Points, fraction: Percentage) -> String {
    match (points.0 != 0.0, fraction.0 != 0.0) {
        (true, true) => format!("calc({} + {}%)", num(points), num(fraction.0 * 100.0)),
        (false, true) => format!("{}%", num(fraction.0 * 100.0)),
        _ => num(points),
    }
}

/// `{ width, height }`: both members are required.
fn size(width: impl Num, height: impl Num) -> String {
    format!("width={} height={}", num(width), num(height))
}

/// `{ top?, right?, bottom?, left? }`.
fn insets(e: &EdgeInsets) -> String {
    let mut o = Object::default();
    for (name, v) in [
        ("top", e.top),
        ("right", e.right),
        ("bottom", e.bottom),
        ("left", e.left),
    ] {
        o.opt(name, (v.0 != 0.0).then(|| num(v)));
    }
    o.done()
}

/// A scroll view's `fadingEdgeLength`, its ends that fade: `{}` for none.
#[cfg(nsh_has_fading_edge)]
fn fading_edge(f: &nsh_core::FadingEdge) -> String {
    let mut o = Object::default();
    for (name, v) in [("start", f.start), ("end", f.end)] {
        o.opt(name, (v.0 != 0.0).then(|| num(v)));
    }
    o.done()
}

fn bezier(e: [f32; 4]) -> String {
    format!(
        "cubic-bezier({}, {}, {}, {})",
        num(e[0]),
        num(e[1]),
        num(e[2]),
        num(e[3])
    )
}

/// One spelling per shape, including the two limits. Other K values use
/// their shortest round-trippable spelling, so nearby curves stay distinct.
#[cfg(nsh_has_corner_shape)]
pub(crate) fn corner_shape(shape: &nsh_core::CornerShape) -> String {
    use nsh_core::CornerShape as Shape;
    for (value, name) in [
        (Shape::ROUND, "round"),
        (Shape::SQUIRCLE, "squircle"),
        (Shape::SQUARE, "square"),
        (Shape::BEVEL, "bevel"),
        (Shape::SCOOP, "scoop"),
        (Shape::NOTCH, "notch"),
    ] {
        if *shape == value {
            return name.into();
        }
    }
    format!("superellipse({})", shape.exponent())
}

#[cfg(nsh_has_corner_shape)]
pub(crate) const CORNER_SHAPE_KEYS: [&str; 4] = [
    "cornerTopLeftShape",
    "cornerTopRightShape",
    "cornerBottomRightShape",
    "cornerBottomLeftShape",
];

/// CSS shorthand order is TL TR BR BL; the third value repeats TR at BL.
#[cfg(nsh_has_corner_shape)]
pub(crate) fn corner_shapes(shapes: &nsh_core::geometry::Corners<nsh_core::CornerShape>) -> String {
    let values = shapes.to_array().map(|shape| corner_shape(&shape));
    let count = if values[1] != values[3] {
        4
    } else if values[0] != values[2] {
        3
    } else if values[0] != values[1] {
        2
    } else {
        1
    };
    values[..count].join(" ")
}

fn border_style(s: BorderStyle) -> &'static str {
    match s {
        BorderStyle::Solid => "solid",
        BorderStyle::Dashed => "dashed",
        BorderStyle::Dotted => "dotted",
    }
}

fn role(r: AccessibilityRole) -> &'static str {
    r.js_name()
}

/// `transform` as CSS writes it, `none` when empty.
fn transform(s: &ViewStyle) -> String {
    let ops: Vec<String> = s
        .transform
        .ops()
        .iter()
        .map(|op| {
            let v = num(op.value);
            match op.kind {
                TransformKind::TranslateX => format!("translateX({v})"),
                TransformKind::TranslateY => format!("translateY({v})"),
                TransformKind::Scale => format!("scale({v})"),
                TransformKind::ScaleX => format!("scaleX({v})"),
                TransformKind::ScaleY => format!("scaleY({v})"),
                TransformKind::Rotate => format!("rotate({v}deg)"),
                TransformKind::RotateX => format!("rotateX({v}deg)"),
                TransformKind::RotateY => format!("rotateY({v}deg)"),
                TransformKind::SkewX => format!("skewX({v}deg)"),
                TransformKind::SkewY => format!("skewY({v}deg)"),
                TransformKind::Perspective => format!("perspective({v})"),
                TransformKind::TranslateXFraction => {
                    format!("translateX({}%)", num(op.value * 100.0))
                }
                TransformKind::TranslateYFraction => {
                    format!("translateY({}%)", num(op.value * 100.0))
                }
            }
        })
        .collect();
    if ops.is_empty() {
        "none".into()
    } else {
        ops.join(" ")
    }
}

fn filters(list: &[Filter]) -> String {
    if list.is_empty() {
        return "none".into();
    }
    list.iter()
        .map(|f| match *f {
            Filter::Blur(v) => format!("blur({})", num(v)),
            Filter::Brightness(v) => format!("brightness({})", num(v)),
            Filter::Contrast(v) => format!("contrast({})", num(v)),
            Filter::Grayscale(v) => format!("grayscale({})", num(v)),
            Filter::HueRotate(v) => format!("hue-rotate({}deg)", num(v.to_degrees())),
            Filter::Invert(v) => format!("invert({})", num(v)),
            Filter::Opacity(v) => format!("opacity({})", num(v)),
            Filter::Saturate(v) => format!("saturate({})", num(v)),
            Filter::Sepia(v) => format!("sepia({})", num(v)),
            Filter::DropShadow {
                offset_x,
                offset_y,
                blur,
                color: c,
            } => format!(
                "drop-shadow({} {} {} {})",
                num(offset_x),
                num(offset_y),
                num(blur),
                color(c)
            ),
        })
        .collect::<Vec<_>>()
        .join(" ")
}

fn definite(length: DefiniteLength) -> String {
    match length {
        DefiniteLength::Absolute(v) => num(v.to_points(REM_SIZE)),
        DefiniteLength::Fraction(f) => format!("{}%", num(f.0 * 100.0)),
    }
}

fn gradient(g: &Gradient) -> String {
    let at =
        |x: Percentage, y: Percentage| format!("at {}% {}%", num(x.0 * 100.0), num(y.0 * 100.0));
    let (name, head) = match g.kind {
        GradientKind::Linear { angle } => {
            ("linear-gradient", format!("{}deg", num(angle.to_degrees())))
        }
        GradientKind::LinearCorner { right, bottom } => (
            "linear-gradient",
            format!(
                "to {} {}",
                if bottom { "bottom" } else { "top" },
                if right { "right" } else { "left" }
            ),
        ),
        GradientKind::Radial { circle, size, x, y } => (
            "radial-gradient",
            format!(
                "{} {} {}",
                if circle { "circle" } else { "ellipse" },
                match size {
                    GradientSize::ClosestSide => "closest-side".to_owned(),
                    GradientSize::ClosestCorner => "closest-corner".to_owned(),
                    GradientSize::FarthestSide => "farthest-side".to_owned(),
                    GradientSize::FarthestCorner => "farthest-corner".to_owned(),
                    #[cfg(nsh_has_radial_radii)]
                    GradientSize::Radii { x, y } => {
                        if circle {
                            definite(x)
                        } else {
                            format!("{} {}", definite(x), definite(y))
                        }
                    }
                },
                at(x, y)
            ),
        ),
        GradientKind::Conic { from, x, y } => (
            "conic-gradient",
            format!("from {}deg {}", num(from.to_degrees()), at(x, y)),
        ),
    };
    let stops = g.stops.iter().map(|s| match s.position {
        Some(DefiniteLength::Fraction(p)) => {
            format!("{} {}%", color(s.color), num(p.0 * 100.0))
        }
        Some(DefiniteLength::Absolute(l)) => {
            format!("{} {}", color(s.color), num(l.to_points(REM_SIZE)))
        }
        None => color(s.color),
    });
    format!(
        "{}{name}({head}, {})",
        if g.repeating { "repeating-" } else { "" },
        list(stops)
    )
}

/// `autoComplete`'s value, as React Native names it.
fn auto_fill(a: nsh_core::AutoFill) -> &'static str {
    use nsh_core::AutoFill as A;
    match a {
        A::Default => "default",
        A::Off => "off",
        A::Username => "username",
        A::Password => "password",
        A::NewPassword => "new-password",
        A::OneTimeCode => "one-time-code",
        A::Email => "email",
        A::Tel => "tel",
        A::Name => "name",
        A::GivenName => "given-name",
        A::FamilyName => "family-name",
        A::MiddleName => "additional-name",
        A::Nickname => "nickname",
        A::Organization => "organization",
        A::StreetAddress => "street-address",
        A::AddressLine1 => "address-line1",
        A::AddressLine2 => "address-line2",
        A::City => "address-level2",
        A::Region => "address-level1",
        A::PostalCode => "postal-code",
        A::Country => "country",
        A::CreditCardNumber => "cc-number",
        A::CreditCardExpiration => "cc-exp",
        A::CreditCardSecurityCode => "cc-csc",
        A::CreditCardName => "cc-name",
        A::Url => "url",
        A::Birthdate => "birthdate",
    }
}

/// The forms of values are what the scripts hold: they never change.
#[test]
fn values_are_written_as_apps_write_them() {
    assert_eq!(num(8.0), "8");
    assert_eq!(num(0.5), "0.5");
    assert_eq!(num(-3.0), "-3");
    assert_eq!(num(-0.0), "0");
    assert_eq!(num(1.0 / 3.0), "0.333");
    assert_eq!(num(0.1), "0.1");
    assert_eq!(color(Color::rgba(255, 0, 16, 128)), "#ff001080");
    let mut style = ViewStyle::default();
    style.transform.push(TransformKind::Rotate, 45.0);
    style.transform.push(TransformKind::Scale, 2.0);
    style.transform.push(TransformKind::TranslateXFraction, 0.5);
    assert_eq!(transform(&style), "rotate(45deg) scale(2) translateX(50%)");
    assert_eq!(
        insets(&EdgeInsets {
            top: Points(4.0),
            left: Points(2.0),
            ..Default::default()
        }),
        "top=4 left=2"
    );
    assert_eq!(insets(&EdgeInsets::default()), "{}");
    assert_eq!(key("ios.keyboardAppearance"), "keyboardAppearance");
    let view = Mounted {
        kind: Some(ViewKind::View),
        ..Default::default()
    };
    let styles = view.styles(None);
    assert_eq!(styles["backgroundColor"], "#00000000");
    assert_eq!(styles["opacity"], "1");
    assert_eq!(styles["transformOrigin"], "50% 50% 0");
    assert_eq!(view.props()["accessibilityState"], "{}");
    let image = Mounted {
        kind: Some(ViewKind::Image),
        ..Default::default()
    };
    assert_eq!(image.styles(None)["objectPosition"], "left 50% top 50%");
    assert_eq!(view.props()["backdropMaterial"], "ultraThin");
    let mut view = Mounted {
        style: Some(Box::default()),
        ..view
    };
    view.style.as_mut().unwrap().backdrop_material = nsh_core::BackdropMaterial::Regular;
    assert_eq!(view.props()["backdropMaterial"], "regular");

    let mut input = Mounted {
        kind: Some(ViewKind::Input),
        ..Default::default()
    };
    assert_eq!(input.props()["pasteBehavior"], "insert");
    let config = InputConfig {
        paste_behavior: nsh_core::PasteBehavior::Report,
        ..InputConfig::default()
    };
    input.apply(&MountItem::Input {
        id: 1,
        config: Box::new(config),
    });
    assert_eq!(input.props()["pasteBehavior"], "report");

    let mut scroll = Mounted {
        kind: Some(ViewKind::Scroll),
        ..Default::default()
    };
    assert!(!scroll.props().contains_key("refreshIndicator"));
    scroll.behavior = Some(Box::new(ScrollBehavior {
        refresh_indicator: Some(Points(72.0)),
        ..Default::default()
    }));
    assert_eq!(scroll.props()["refreshIndicator"], "height=72");
}

/// Keys added after the ones above, read from what the platform is told
/// to do with a view rather than what it is set to:
///
/// - `contentOffset` (scroll views and lists): where the platform holds
///   the view scrolled, `{ x?, y? }`: the last `ScrollTo` it was told
///   (`contentOffset`, a list starting at its end, `scrollTo()`), moved
///   by the `ScrollBy`s since and set by the script's `scroll` steps (the
///   user); missing until one of them;
/// - `zoomScale` (scroll views): the zoom the platform was last told;
/// - `stickyHeaderIndices` (lists): the sticky cells as the platform pins
///   them, `start=<n> end=<n>` each (content points along the main axis,
///   `end` `Infinity` for the last), in the core's order;
/// - `scrollValue`, `pullValue`, `pan` (`{ x?, y? }`), `pinch`
///   (`{ scale? }`), `rotation` (`{ angle? }`): the animated values the
///   scroll offset, the pull past the top and the gestures drive, each
///   written as the value it was created with (so a script tells them
///   apart);
/// - `selectedRange` (inputs): the selection the platform was last told
///   to make (`selectedRange`, a ref's `setSelection`), `start=<n> end=<n>`
///   in UTF-16 units; missing until one;
/// - the status bar (the root, the `statusbar` step): what the platform
///   was last told to show (`Command::StatusBar`: `nsh.json`'s default
///   under the pages' and dialogs' `statusBar`, field by field), as
///   [`Mounted::status_bar`] writes it; missing until it is told.
#[derive(Default, Clone)]
struct Later {
    offset: Option<(f32, f32)>,
    selection: Option<(u32, u32)>,
    zoom: Option<f32>,
    sticky: Option<Vec<(f32, f32)>>,
    /// `pan.x`, `pan.y`, `pinch.scale`, `rotation.angle`, by animated
    /// node.
    gestures: Option<[Option<nsh_core::animation::NodeId>; 4]>,
    scroll_value: Option<nsh_core::animation::NodeId>,
    pull_value: Option<nsh_core::animation::NodeId>,
    status_bar: Option<nsh_core::StatusBarConfig>,
}

impl Later {
    fn apply(&mut self, item: &MountItem) {
        match item {
            MountItem::Command { command, .. } => match *command {
                nsh_core::Command::StatusBar(config) => self.status_bar = Some(config),
                nsh_core::Command::ScrollTo { x, y, .. } => self.offset = Some((x.0, y.0)),
                nsh_core::Command::ZoomTo { scale, .. } => self.zoom = Some(scale),
                nsh_core::Command::SetSelection { start, end } => {
                    self.selection = Some((start, end));
                }
                _ => {}
            },
            MountItem::ScrollBy { dx, dy, .. } => {
                let (x, y) = self.offset.unwrap_or_default();
                self.offset = Some((x + dx.0, y + dy.0));
            }
            MountItem::StickyCells { cells, .. } => {
                self.sticky = Some(cells.iter().map(|c| (c.start.0, c.end.0)).collect());
            }
            MountItem::Gestures { values, .. } => {
                self.gestures = Some([values.pan_x, values.pan_y, values.pinch, values.rotation]);
            }
            MountItem::ScrollConfig {
                scroll_value,
                pull_value,
                ..
            } => {
                self.scroll_value = *scroll_value;
                self.pull_value = *pull_value;
            }
            _ => {}
        }
    }

    fn props(&self, kind: Option<ViewKind>, out: &mut Out) {
        let animated = |node: Option<nsh_core::animation::NodeId>| {
            let node = node?;
            ANIMATED.with(|a| a.borrow().get(&node).map(|v| num(*v)))
        };
        if kind == Some(ViewKind::Scroll) {
            if let Some((x, y)) = self.offset {
                let mut o = Object::default();
                o.opt("x", (x != 0.0).then(|| num(x)));
                o.opt("y", (y != 0.0).then(|| num(y)));
                out.put("contentOffset", o.done());
            }
            if let Some(v) = self.zoom {
                out.put("zoomScale", num(v));
            }
            if let Some(cells) = &self.sticky {
                out.put(
                    "stickyHeaderIndices",
                    list(cells.iter().map(|(s, e)| {
                        let end = if e.is_finite() {
                            num(*e)
                        } else {
                            "Infinity".into()
                        };
                        format!("start={} end={end}", num(*s))
                    })),
                );
            }
            if let Some(v) = animated(self.scroll_value) {
                out.put("scrollValue", v);
            }
            if let Some(v) = animated(self.pull_value) {
                out.put("pullValue", v);
            }
        }
        if let Some((start, end)) = self.selection {
            let mut o = Object::default();
            o.opt("start", Some(start.to_string()));
            o.opt("end", Some(end.to_string()));
            out.put("selectedRange", o.done());
        }
        if let Some([x, y, scale, angle]) = self.gestures {
            let mut o = Object::default();
            o.opt("x", animated(x));
            o.opt("y", animated(y));
            if x.is_some() || y.is_some() {
                out.put("pan", o.done());
            }
            if scale.is_some() {
                let mut o = Object::default();
                o.opt("scale", animated(scale));
                out.put("pinch", o.done());
            }
            if angle.is_some() {
                let mut o = Object::default();
                o.opt("angle", animated(angle));
                out.put("rotation", o.done());
            }
        }
    }
}

impl Mounted {
    /// Whether the view is a scroll view (a list's included).
    pub(crate) fn is_scroll(&self) -> bool {
        self.kind == Some(ViewKind::Scroll)
    }

    /// The kind of view it was created as.
    pub(crate) fn kind(&self) -> Option<ViewKind> {
        self.kind
    }

    /// A screen that asks before going back (`ScreenConfig::prevent_back`).
    pub(crate) fn prevent_back(&self) -> bool {
        self.screen.as_ref().is_some_and(|s| s.prevent_back)
    }

    /// A modal the user's back closes natively
    /// (`ModalConfig::close_on_escape`), once the platform was told so.
    pub(crate) fn close_on_escape(&self) -> bool {
        self.modal.as_ref().is_some_and(|m| m.close_on_escape)
    }

    /// The interaction states the platform reports of the view
    /// ([`MountItem::TrackStates`]).
    pub(crate) fn tracked(&self) -> u16 {
        self.tracked
    }

    /// Whether the view itself is disabled (its accessibility state).
    pub(crate) fn disabled(&self) -> bool {
        self.props
            .as_ref()
            .is_some_and(|p| p.accessibility.state.disabled)
    }

    /// Whether Tab stops at the view where it stops at views (macOS, the
    /// web), disabled aside: an input that edits, or a view
    /// [`ViewProps::focus_stop`] takes (one that takes presses unless
    /// `focusable={false}`, a `focusable={true}` one whether or not it
    /// does).
    pub(crate) fn tab_stop(&self) -> bool {
        if self.is_input() {
            return self
                .input
                .as_ref()
                .map_or_else(|| InputConfig::default().editable, |c| c.editable);
        }
        let props = ViewProps {
            focusable: self.props.as_ref().and_then(|p| p.focusable),
            ..Default::default()
        };
        props.focus_stop(self.listens(EventKind::Press))
    }

    /// An input's configuration as the platform was last told it (the
    /// defaults until it was).
    pub(crate) fn input_config(&self) -> InputConfig {
        self.input.as_deref().cloned().unwrap_or_default()
    }

    /// Whether the view is a text input.
    pub(crate) fn is_input(&self) -> bool {
        self.kind == Some(ViewKind::Input)
    }

    /// Whether neither the view nor what it holds shows
    /// (`visibility: hidden`, as a list's spare cells are).
    pub(crate) fn hidden(&self) -> bool {
        self.style.as_ref().is_some_and(|s| s.hidden)
    }

    /// The status bar the platform was last told to show (on the root):
    /// `foreground` (`auto`, `light`, `dark`, as `StatusBarForeground`
    /// names them), `hidden` and `animated`, each always written; `None`
    /// until the platform is told.
    pub(crate) fn status_bar(&self) -> Option<Out> {
        let config = self.later.status_bar?;
        let mut out = Out::new();
        out.put(
            "foreground",
            match config.style {
                nsh_core::StatusBarStyle::Default => "auto",
                nsh_core::StatusBarStyle::Light => "light",
                nsh_core::StatusBarStyle::Dark => "dark",
            }
            .into(),
        );
        out.put("hidden", config.hidden.to_string());
        out.put("animated", config.animated.to_string());
        Some(out)
    }

    /// The operations of the canvas's latest drawing, as drawing.rs writes
    /// them; none until it drew (or for a view that is no canvas).
    /// Whether a canvas drew here.
    pub(crate) fn draws(&self) -> bool {
        self.drawing.is_some()
    }

    pub(crate) fn drawing(&self) -> Vec<String> {
        self.drawing
            .as_deref()
            .map(crate::drawing::ops)
            .unwrap_or_default()
    }

    /// The user scrolled the view to `x`, `y` (a script's `scroll` step).
    pub(crate) fn scrolled(&mut self, x: f32, y: f32) {
        self.later.offset = Some((x, y));
    }
}

thread_local! {
    /// The value each animated node of the run on this thread was created
    /// with: the mount items create them before views bind them.
    static ANIMATED: std::cell::RefCell<std::collections::HashMap<nsh_core::animation::NodeId, f32>> =
        Default::default();
}

/// The value animated node `node` of the run on this thread was created
/// with.
pub(crate) fn animated_value(node: nsh_core::animation::NodeId) -> Option<f32> {
    ANIMATED.with(|a| a.borrow().get(&node).copied())
}

thread_local! {
    /// The animation graph of the run on this thread, as a platform keeps
    /// it beside its views, and when the run started (the graph's clock).
    static LIVE: std::cell::RefCell<(nsh_core::animation::Animator, std::time::Instant)> =
        std::cell::RefCell::new((Default::default(), std::time::Instant::now()));
}

/// Runs the animation graph of the run on this thread to now, as a
/// platform does each frame: the animations that ended since the last
/// call, for the engine (what JS awaits, a plot scope's memory of its
/// appears).
pub(crate) fn tick() -> Vec<nsh_core::animation::Finished> {
    LIVE.with(|l| {
        let (animator, start) = &mut *l.borrow_mut();
        animator.tick(start.elapsed().as_secs_f64());
        std::mem::take(&mut animator.finished)
    })
}

/// The user scrolled view `id` to `x`, `y` and let go (a script's `scroll`
/// step), as a platform tells the graph beside its views: the value bound
/// to the view's offset follows it, and the snapping values that follow
/// that settle, the view at rest.
pub(crate) fn scrolled(id: nsh_core::NodeId, x: f32, y: f32) {
    LIVE.with(|l| {
        let (animator, start) = &mut *l.borrow_mut();
        animator.tick(start.elapsed().as_secs_f64());
        let at = nsh_core::geometry::point(nsh_core::geometry::px(x), nsh_core::geometry::px(y));
        if animator.scrolled(id, at) {
            animator.scroll_ended(id);
        }
    });
}

/// The app scrolled view `id` to `x`, `y` (`scrollTo()`, `scrollToEnd()`),
/// as a platform tells the graph beside its views after a batch (`nsh
/// test`'s): the value bound to the view's offset follows it; nothing
/// settles, as no finger let go.
pub(crate) fn moved(id: nsh_core::NodeId, x: f32, y: f32) {
    LIVE.with(|l| {
        let (animator, start) = &mut *l.borrow_mut();
        animator.tick(start.elapsed().as_secs_f64());
        let at = nsh_core::geometry::point(nsh_core::geometry::px(x), nsh_core::geometry::px(y));
        animator.scrolled(id, at);
    });
}

/// What the animations bound to view `id` set on it now, as `<name>
/// <value>` pairs: `opacity`, `backgroundColor`, `borderColor`, `color`,
/// `transform.<i>` (an entry of its transform list) and `slot.<i>` (an
/// argument of its canvas's drawing), each written as the style keys and
/// drawings are.
pub(crate) fn live(id: nsh_core::NodeId) -> Vec<(String, String)> {
    LIVE.with(|l| {
        let (animator, start) = &mut *l.borrow_mut();
        animator.tick(start.elapsed().as_secs_f64());
        let mut out = Vec::new();
        animator.write(
            |view| (view == id).then_some(()),
            |(), values, canvas| {
                let mut put = |name: String, value: String| out.push((name, value));
                if let Some(v) = values.opacity {
                    put("opacity".into(), num(v));
                }
                if let Some(c) = values.background {
                    put("backgroundColor".into(), color(c));
                }
                if let Some(c) = values.border_color {
                    put("borderColor".into(), color(c));
                }
                if let Some(c) = values.color {
                    put("color".into(), color(c));
                }
                for (i, t) in values.transform.iter().enumerate() {
                    if let Some(v) = t {
                        put(format!("transform.{i}"), num(*v));
                    }
                }
                for (k, v) in canvas {
                    put(format!("slot.{k}"), num(v.number()));
                }
            },
        );
        out
    })
}

/// Takes in the animated values `item` creates and the animations it
/// starts and binds; `None` starts a run.
pub(crate) fn animated(item: Option<&MountItem>) {
    LIVE.with(|l| match item {
        None => *l.borrow_mut() = (Default::default(), std::time::Instant::now()),
        Some(item) => l.borrow_mut().0.apply(item),
    });
    ANIMATED.with(|a| match item {
        None => a.borrow_mut().clear(),
        Some(MountItem::Animation(nsh_core::animation::AnimationOp::CreateValue {
            node,
            value,
        })) => {
            a.borrow_mut().insert(*node, *value);
        }
        Some(_) => {}
    });
}

#[cfg(nsh_has_macos_backdrop)]
#[test]
fn material_values_distinguish_defaults_from_removal() {
    let mut backdrop = nsh_core::MacOsBackdrop::default();
    backdrop.material = nsh_core::MacOsBackdropMaterial::HudWindow;
    backdrop.blending = nsh_core::MacOsBackdropBlending::BehindWindow;
    backdrop.state = nsh_core::MacOsBackdropState::FollowsWindowActiveState;
    let mut view = Mounted {
        style: Some(Box::new(ViewStyle {
            macos_backdrop: Some(backdrop),
            ..ViewStyle::default()
        })),
        ..Mounted::default()
    };
    assert_eq!(key("macos.backdrop"), "backdrop");
    assert_eq!(
        view.props()["backdrop"],
        "material=hudWindow blending=behindWindow state=followsWindowActiveState"
    );
    view.style.as_mut().unwrap().macos_backdrop = Some(nsh_core::MacOsBackdrop::default());
    assert_eq!(view.props()["backdrop"], "{}");
    view.style.as_mut().unwrap().macos_backdrop = None;
    assert!(!view.props().contains_key("backdrop"));
}

#[cfg(nsh_has_windows_backdrop)]
#[test]
fn windows_backdrop_values_set_and_clear() {
    let mut view = Mounted {
        style: Some(Box::new(ViewStyle {
            windows_backdrop: Some(nsh_core::WindowsBackdrop::default()),
            ..ViewStyle::default()
        })),
        ..Mounted::default()
    };
    assert_eq!(key("windows.backdrop"), "windows.backdrop");
    assert_eq!(view.props()[key("windows.backdrop")], "material=blur");
    assert!(!view.props().contains_key(key("macos.backdrop")));
    view.style.as_mut().unwrap().windows_backdrop = None;
    assert!(!view.props().contains_key(key("windows.backdrop")));
}

#[cfg(nsh_has_corner_shape)]
#[test]
fn corner_shapes_keep_custom_parameters_and_reset() {
    use nsh_core::CornerShape as Shape;
    let mut view = Mounted::default();
    assert_eq!(view.styles(None)["cornerShape"], "round");
    view.style = Some(Box::default());
    for (shape, expected) in [
        (Shape::SQUIRCLE, "squircle"),
        (Shape::SQUARE, "square"),
        (Shape::NOTCH, "notch"),
        (Shape::SCOOP, "scoop"),
        (Shape::BEVEL, "bevel"),
        (Shape::superellipse(-1.75).unwrap(), "superellipse(-1.75)"),
        (Shape::ROUND, "round"),
    ] {
        view.style.as_mut().unwrap().set_corner_shape(shape);
        assert_eq!(view.styles(None)["cornerShape"], expected);
        for key in CORNER_SHAPE_KEYS {
            assert_eq!(view.styles(None)[key], expected);
        }
    }
}

#[cfg(nsh_has_corner_shape)]
#[test]
fn corner_shapes_use_css_shorthand_and_physical_order() {
    use nsh_core::{CornerShape as Shape, Style, StyleValue, geometry::Corners};
    let mut view = Mounted::default();
    for value in [
        "squircle",
        "squircle round",
        "squircle round bevel",
        "squircle round bevel notch",
        "superellipse(-1.75) round superellipse(3.125) notch",
    ] {
        let mut style = Style::default();
        style.set("cornerShape", StyleValue::Str(value)).unwrap();
        view.style = Some(Box::new(style.view));
        let out = view.styles(None);
        assert_eq!(out["cornerShape"], value);
        let shapes = view.style.as_ref().unwrap().corner_shape().to_array();
        for (key, shape) in CORNER_SHAPE_KEYS.into_iter().zip(&shapes) {
            assert_eq!(out[key], corner_shape(shape));
        }
        let mut roundtrip = Style::default();
        roundtrip
            .set("cornerShape", StyleValue::Str(&out["cornerShape"]))
            .unwrap();
        assert_eq!(roundtrip.view.corner_shape().to_array(), shapes);
    }
    for (value, expected) in [
        ("round round round round", "round"),
        ("squircle round squircle round", "squircle round"),
        ("squircle round bevel round", "squircle round bevel"),
        ("squircle round squircle", "squircle round"),
    ] {
        let mut style = Style::default();
        style.set("cornerShape", StyleValue::Str(value)).unwrap();
        view.style = Some(Box::new(style.view));
        assert_eq!(view.styles(None)["cornerShape"], expected);
    }
    let mut style = Style::default();
    for (key, value) in CORNER_SHAPE_KEYS
        .into_iter()
        .zip(["squircle", "bevel", "scoop", "notch"])
    {
        style.set(key, StyleValue::Str(value)).unwrap();
    }
    view.style = Some(Box::new(style.view.clone()));
    assert_eq!(
        view.styles(None)["cornerShape"],
        "squircle bevel scoop notch"
    );
    for key in CORNER_SHAPE_KEYS {
        let before = style.view.corner_shape().to_array();
        style.set(key, StyleValue::Str("round")).unwrap();
        view.style = Some(Box::new(style.view.clone()));
        assert_eq!(view.styles(None)[key], "round");
        for (other, shape) in CORNER_SHAPE_KEYS.into_iter().zip(before) {
            if other != key {
                assert_eq!(view.styles(None)[other], corner_shape(&shape));
            }
        }
    }
    assert_eq!(view.styles(None)["cornerShape"], "round");
    view.style.as_mut().unwrap().set_corner_shape(Corners {
        top_left: Shape::SQUIRCLE,
        top_right: Shape::ROUND,
        bottom_right: Shape::SQUIRCLE,
        bottom_left: Shape::ROUND,
    });
    assert_eq!(view.styles(None)["cornerShape"], "squircle round");
    view.style.as_mut().unwrap().set_corner_shape(Shape::ROUND);
    assert_eq!(view.styles(None)["cornerShape"], "round");
    for key in CORNER_SHAPE_KEYS {
        assert_eq!(view.styles(None)[key], "round");
    }
    view.style.as_mut().unwrap().set_corner_shape(Shape::SQUARE);
    view.style.as_mut().unwrap().continuous_corners = true;
    assert_eq!(view.styles(None)["borderCurve"], "continuous");
    assert_eq!(view.styles(None)["cornerShape"], "round");
    for key in CORNER_SHAPE_KEYS {
        assert_eq!(view.styles(None)[key], "round");
    }
    view.style
        .as_mut()
        .unwrap()
        .set_corner_shape(Shape::SQUIRCLE);
    assert_eq!(view.styles(None)["borderCurve"], "circular");
    assert_eq!(view.styles(None)["cornerShape"], "squircle");
}

#[cfg(nsh_has_glass_tint)]
#[test]
fn glass_tint_values_preserve_alpha_and_clear() {
    let mut view = Mounted {
        style: Some(Box::new(ViewStyle {
            glass_tint_color: Some(Color(0xff000080)),
            ..ViewStyle::default()
        })),
        ..Mounted::default()
    };
    assert_eq!(view.styles(None)["glassTintColor"], "#ff000080");
    view.style.as_mut().unwrap().glass_tint_color = Some(Color(0x00ff0040));
    assert_eq!(view.styles(None)["glassTintColor"], "#00ff0040");
    view.style.as_mut().unwrap().glass_tint_color = None;
    assert!(!view.styles(None).contains_key("glassTintColor"));
}

#[cfg(nsh_has_glass_interactive)]
#[test]
fn glass_effect_values_include_interactive_and_reset() {
    let mut view = Mounted::default();
    assert_eq!(view.styles(None)["glassEffect"], "none");
    assert_eq!(view.blank().styles(None)["glassEffect"], "none");
    view.style = Some(Box::new(ViewStyle {
        glass_effect: nsh_core::GlassEffect::Regular,
        glass_interactive: true,
        ..ViewStyle::default()
    }));
    assert_eq!(view.styles(None)["glassEffect"], "regular interactive");
    view.style.as_mut().unwrap().glass_interactive = false;
    assert_eq!(view.styles(None)["glassEffect"], "regular");
    view.style.as_mut().unwrap().glass_effect = nsh_core::GlassEffect::None;
    view.style.as_mut().unwrap().glass_interactive = true;
    assert_eq!(view.styles(None)["glassEffect"], "none");
    assert!(!view.styles(None).contains_key("glassInteractive"));
}
