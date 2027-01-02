use nsh_core::{Prop, Style, StyleValue, element::TsTypes, js::host::HostProps};

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rustc-check-cfg=cfg(nsh_has_macos_backdrop)");
    println!("cargo:rustc-check-cfg=cfg(nsh_has_windows_backdrop)");
    println!("cargo:rustc-check-cfg=cfg(nsh_has_corner_shape)");
    println!("cargo:rustc-check-cfg=cfg(nsh_has_glass_tint)");
    println!("cargo:rustc-check-cfg=cfg(nsh_has_glass_interactive)");
    println!("cargo:rustc-check-cfg=cfg(nsh_has_accent_color)");
    println!("cargo:rustc-check-cfg=cfg(nsh_has_window_controls)");
    println!("cargo:rustc-check-cfg=cfg(nsh_has_web_element)");
    println!("cargo:rustc-check-cfg=cfg(nsh_has_accessibility_description)");
    println!("cargo:rustc-check-cfg=cfg(nsh_has_scrollbar_inset)");
    println!("cargo:rustc-check-cfg=cfg(nsh_has_smooth_wheel)");
    println!("cargo:rustc-check-cfg=cfg(nsh_has_wheel_momentum)");
    println!("cargo:rustc-check-cfg=cfg(nsh_has_fading_edge)");
    println!("cargo:rustc-check-cfg=cfg(nsh_has_header_shadow_visible)");
    println!("cargo:rustc-check-cfg=cfg(nsh_has_header_background_on_scroll)");
    println!("cargo:rustc-check-cfg=cfg(nsh_has_header_title_align)");
    println!("cargo:rustc-check-cfg=cfg(nsh_has_select_text_on_focus)");
    println!("cargo:rustc-check-cfg=cfg(nsh_has_spell_check)");
    println!("cargo:rustc-check-cfg=cfg(nsh_has_paste_max_size)");
    println!("cargo:rustc-check-cfg=cfg(nsh_has_clip_path)");
    println!("cargo:rustc-check-cfg=cfg(nsh_has_clip_polygon)");
    println!("cargo:rustc-check-cfg=cfg(nsh_has_radial_radii)");
    println!("cargo:rustc-check-cfg=cfg(nsh_has_font_variations)");
    println!("cargo:rustc-check-cfg=cfg(nsh_has_pan_edge)");
    println!("cargo:rustc-check-cfg=cfg(nsh_has_allow_origin)");
    println!("cargo:rustc-check-cfg=cfg(nsh_has_webview_zoomable)");

    // The checker must still compile against NSH checkouts predating these
    // fields, so detect the public API before referring to their Rust fields.
    let mut specs = Vec::new();
    Prop::specs(&mut TsTypes::default(), &mut specs);
    if specs
        .iter()
        .any(|spec| spec.name == "backdrop" && format!("{:?}", spec.platform) == "Macos")
    {
        println!("cargo:rustc-cfg=nsh_has_macos_backdrop");
    }
    if specs
        .iter()
        .any(|spec| spec.name == "backdrop" && format!("{:?}", spec.platform) == "Windows")
        && nsh_core::js::host::declarations().contains("export interface WindowsBackdrop {")
    {
        println!("cargo:rustc-cfg=nsh_has_windows_backdrop");
    }
    if specs.iter().any(|spec| spec.name == "windowControl") {
        println!("cargo:rustc-cfg=nsh_has_window_controls");
    }
    // By the platform's name: older checkouts have no `Platform::Web`.
    if specs
        .iter()
        .any(|spec| spec.name == "element" && format!("{:?}", spec.platform) == "Web")
    {
        println!("cargo:rustc-cfg=nsh_has_web_element");
    }
    if specs
        .iter()
        .any(|spec| spec.name == "accessibilityDescription")
    {
        println!("cargo:rustc-cfg=nsh_has_accessibility_description");
    }
    if specs.iter().any(|spec| spec.name == "scrollbarInset") {
        println!("cargo:rustc-cfg=nsh_has_scrollbar_inset");
    }
    if specs.iter().any(|spec| spec.name == "smoothWheel") {
        println!("cargo:rustc-cfg=nsh_has_smooth_wheel");
    }
    if specs.iter().any(|spec| spec.name == "wheelMomentum") {
        println!("cargo:rustc-cfg=nsh_has_wheel_momentum");
    }
    if specs.iter().any(|spec| spec.name == "spellCheck") {
        println!("cargo:rustc-cfg=nsh_has_spell_check");
    }
    if specs.iter().any(|spec| spec.name == "fadingEdgeLength") {
        println!("cargo:rustc-cfg=nsh_has_fading_edge");
    }
    if specs.iter().any(|spec| spec.name == "headerShadowVisible") {
        println!("cargo:rustc-cfg=nsh_has_header_shadow_visible");
    }
    if specs
        .iter()
        .any(|spec| spec.name == "headerBackgroundOnScroll")
    {
        println!("cargo:rustc-cfg=nsh_has_header_background_on_scroll");
    }
    if specs.iter().any(|spec| spec.name == "headerTitleAlign") {
        println!("cargo:rustc-cfg=nsh_has_header_title_align");
    }
    if specs.iter().any(|spec| spec.name == "selectTextOnFocus") {
        println!("cargo:rustc-cfg=nsh_has_select_text_on_focus");
    }
    if specs.iter().any(|spec| spec.name == "pasteMaxSize") {
        println!("cargo:rustc-cfg=nsh_has_paste_max_size");
    }
    // `panActivation`'s `direction` and `edge` came with the pan payload's
    // `origin`.
    if nsh_core::js::host::declarations().contains("edge?: PanEdge;") {
        println!("cargo:rustc-cfg=nsh_has_pan_edge");
    }
    if specs.iter().any(|spec| spec.name == "allowOrigin") {
        println!("cargo:rustc-cfg=nsh_has_allow_origin");
    }
    // Scroll views had `zoomable` first: the web view's is its own spec.
    if specs
        .iter()
        .any(|spec| spec.name == "zoomable" && spec.on & nsh_core::js::host::on::WEBVIEW != 0)
    {
        println!("cargo:rustc-cfg=nsh_has_webview_zoomable");
    }
    // The scalar cornerShape API predates Corners<CornerShape>. Only the
    // four physical longhands establish that the per-corner API is present.
    if [
        "cornerTopLeftShape",
        "cornerTopRightShape",
        "cornerBottomRightShape",
        "cornerBottomLeftShape",
    ]
    .iter()
    .all(|key| {
        Style::default()
            .set(key, StyleValue::Str("superellipse(2)"))
            .is_ok()
    }) {
        println!("cargo:rustc-cfg=nsh_has_corner_shape");
    }
    if Style::default()
        .set("glassTintColor", StyleValue::Str("#ff0000"))
        .is_ok()
    {
        println!("cargo:rustc-cfg=nsh_has_glass_tint");
    }
    if Style::default()
        .set("glassEffect", StyleValue::Str("regular interactive"))
        .is_ok()
    {
        println!("cargo:rustc-cfg=nsh_has_glass_interactive");
    }
    if Style::default()
        .set("accentColor", StyleValue::Str("#ff0000"))
        .is_ok()
    {
        println!("cargo:rustc-cfg=nsh_has_accent_color");
    }
    if Style::default()
        .set("clipPath", StyleValue::Str("inset(1px)"))
        .is_ok()
    {
        println!("cargo:rustc-cfg=nsh_has_clip_path");
    }
    // `ClipPath` took the place of a lone `ClipInset` with `polygon()`.
    if Style::default()
        .set("clipPath", StyleValue::Str("polygon(0 0, 1px 0, 0 1px)"))
        .is_ok()
    {
        println!("cargo:rustc-cfg=nsh_has_clip_polygon");
    }
    if Style::default()
        .set(
            "backgroundImage",
            StyleValue::Str("radial-gradient(20px, red, blue)"),
        )
        .is_ok()
    {
        println!("cargo:rustc-cfg=nsh_has_radial_radii");
    }
    if Style::default()
        .set("fontVariationSettings", StyleValue::Str("'wdth' 75"))
        .is_ok()
    {
        println!("cargo:rustc-cfg=nsh_has_font_variations");
    }
}
