use eframe::egui::{
    Color32, Visuals, Style, FontDefinitions, FontFamily, FontData, Context, Shadow, Stroke,
    Margin, TextStyle, FontId, vec2, style::{Widgets, WidgetVisuals, Selection},
};

/// Orokin Gold — color principal Warframe
pub const GOLD: Color32 = Color32::from_rgb(0xC8, 0xA8, 0x48);
/// Energy Blue — acentos, links, highlights
pub const ENERGY_BLUE: Color32 = Color32::from_rgb(0x00, 0x78, 0xD7);
/// Void White — texto principal
pub const FG: Color32 = Color32::from_rgb(0xE8, 0xE8, 0xE0);
/// Gris tenue — texto secundario, hints
pub const DIM: Color32 = Color32::from_rgb(0x88, 0x88, 0x80);
/// Fondo oscuro — estilo Void
pub const BG: Color32 = Color32::from_rgb(0x12, 0x12, 0x14);
/// Panel surface
pub const SURFACE: Color32 = Color32::from_rgb(0x1A, 0x1A, 0x1E);
/// Border sutil
pub const BORDER: Color32 = Color32::from_rgb(0x38, 0x30, 0x20);
/// Verde éxito (tools, OK)
pub const OK: Color32 = Color32::from_rgb(0x4E, 0xC8, 0x4E);
/// Rojo error
pub const ERR: Color32 = Color32::from_rgb(0xE8, 0x4E, 0x4E);
/// Acento naranja/oro
pub const ACCENT: Color32 = Color32::from_rgb(0xD8, 0xA0, 0x30);
/// Color usuario (Tenno)
pub const USER_COLOR: Color32 = Color32::from_rgb(0x40, 0xB0, 0xF0);

/// Archivos de fuente monoespaciada preferidos (en orden de preferencia).
const MONO_CANDIDATES: &[&str] = &[
    "JetBrainsMono-Regular.ttf",
    "JetBrainsMonoNL-Regular.ttf",
    "CaskaydiaCoveNFM-Regular.ttf",
    "CaskaydiaCoveNerdFont-Regular.ttf",
    "CaskaydiaCoveNF-Regular.ttf",
    "CascadiaCode.ttf",
    "CascadiaMono.ttf",
    "consola.ttf",
    "DejaVuSansMono.ttf",
    "LiberationMono-Regular.ttf",
];

/// Archivos de fuente proporcional preferidos (en orden de preferencia).
const PROPORTIONAL_CANDIDATES: &[&str] = &[
    "Inter-Regular.ttf",
    "InterVariable.ttf",
    "segoeui.ttf",
    "SegoeUI.ttf",
    "arial.ttf",
    "Roboto-Regular.ttf",
    "OpenSans-Regular.ttf",
    "NotoSans-Regular.ttf",
    "DejaVuSans.ttf",
];

/// Directorios donde buscar fuentes instaladas (Windows, Linux, macOS).
fn font_dirs() -> Vec<std::path::PathBuf> {
    let mut dirs = Vec::new();
    // Windows: fuentes del sistema
    if let Ok(win) = std::env::var("WINDIR") {
        dirs.push(std::path::PathBuf::from(win).join("Fonts"));
    }
    // Windows: fuentes por usuario (JetBrains Mono, Nerd Fonts, etc.)
    if let Ok(local) = std::env::var("LOCALAPPDATA") {
        dirs.push(
            std::path::PathBuf::from(local)
                .join("Microsoft")
                .join("Windows")
                .join("Fonts"),
        );
    }
    // Linux / macOS (por si se compila en otro SO)
    dirs.push(std::path::PathBuf::from(
        "/usr/share/fonts/truetype/dejavu",
    ));
    dirs.push(std::path::PathBuf::from(
        "/usr/share/fonts/truetype/liberation",
    ));
    dirs.push(std::path::PathBuf::from("/usr/share/fonts/truetype"));
    dirs.push(std::path::PathBuf::from("/System/Library/Fonts"));
    dirs
}

/// Verifica que el buffer parezca realmente una fuente (TTF/OTF/TTC/WOFF).
fn looks_like_font(data: &[u8]) -> bool {
    match &data[..4.min(data.len())] {
        // TrueType (\x00\x01\x00\x00), Apple TrueType ("true")
        [0x00, 0x01, 0x00, 0x00] | [b't', b'r', b'u', b'e'] => true,
        // OpenType/CFF ("OTTO")
        [b'O', b'T', b'T', b'O'] => true,
        // TrueType Collection ("ttcf")
        [b't', b't', b'c', b'f'] => true,
        // Encapsulated PostScript (macOS)
        [b'%', b'!', b'P', b'S'] => true,
        _ => false,
    }
}

/// Carga fuentes del sistema desde disco y las registra en `fonts`.
///
/// La familia queda conformada por: fuentes del sistema encontradas (primero)
/// + las fuentes que ya trae egui por defecto (siempre presentes). Así nunca
/// puede quedar un nombre sin datos asociados y la app no panickea.
fn install_system_fonts(
    fonts: &mut FontDefinitions,
    family: FontFamily,
    candidates: &[&str],
) {
    let existing = fonts
        .families
        .get(&family)
        .cloned()
        .unwrap_or_default();

    let mut loaded: Vec<String> = Vec::new();

    for dir in font_dirs() {
        for file in candidates {
            let path = dir.join(file);
            if !path.exists() {
                continue;
            }
            let Ok(data) = std::fs::read(&path) else {
                continue;
            };
            if data.len() < 1024 || !looks_like_font(&data) {
                continue;
            }
            let key = format!(
                "sys_{}",
                path.file_stem().unwrap_or_default().to_string_lossy()
            );
            if fonts.font_data.contains_key(&key) {
                continue;
            }
            fonts.font_data.insert(
                key.clone(),
                std::sync::Arc::new(FontData::from_owned(data)),
            );
            loaded.push(key);
        }
    }

    // Preferencia: fuentes del sistema, luego las embebidas en egui.
    let mut family_list = loaded;
    family_list.extend(existing);
    fonts.families.insert(family, family_list);
}

/// Aplica el tema Warframe al contexto egui.
pub fn apply(ctx: &Context) {
    let mut style = Style::default();

    // Visuals
    style.visuals = Visuals {
        dark_mode: true,
        override_text_color: Some(FG),
        widgets: Widgets {
            noninteractive: WidgetVisuals {
                bg_fill: SURFACE,
                weak_bg_fill: BG,
                fg_stroke: Stroke::new(1.0_f32, FG),
                bg_stroke: Stroke::new(1.0_f32, BORDER),
                rounding: 4.0.into(),
                expansion: 0.0,
            },
            inactive: WidgetVisuals {
                bg_fill: SURFACE,
                weak_bg_fill: BG,
                fg_stroke: Stroke::new(1.0_f32, FG),
                bg_stroke: Stroke::new(1.0_f32, BORDER),
                rounding: 4.0.into(),
                expansion: 0.0,
            },
            hovered: WidgetVisuals {
                bg_fill: Color32::from_rgb(0x28, 0x24, 0x1C),
                weak_bg_fill: BG,
                fg_stroke: Stroke::new(1.0_f32, GOLD),
                bg_stroke: Stroke::new(1.0_f32, GOLD),
                rounding: 4.0.into(),
                expansion: 0.0,
            },
            active: WidgetVisuals {
                bg_fill: Color32::from_rgb(0x30, 0x28, 0x18),
                weak_bg_fill: BG,
                fg_stroke: Stroke::new(1.0_f32, GOLD),
                bg_stroke: Stroke::new(2.0_f32, GOLD),
                rounding: 4.0.into(),
                expansion: 0.0,
            },
            open: WidgetVisuals {
                bg_fill: SURFACE,
                weak_bg_fill: BG,
                fg_stroke: Stroke::new(1.0_f32, FG),
                bg_stroke: Stroke::new(1.0_f32, BORDER),
                rounding: 4.0.into(),
                expansion: 0.0,
            },
        },
        selection: Selection {
            bg_fill: Color32::from_rgba_premultiplied(0xC8, 0xA8, 0x48, 0x60),
            stroke: Stroke::new(1.0_f32, GOLD),
        },
        hyperlink_color: ENERGY_BLUE,
        faint_bg_color: BG,
        extreme_bg_color: BG,
        code_bg_color: Color32::from_rgb(0x0A, 0x0A, 0x0C),
        warn_fg_color: Color32::from_rgb(0xF0, 0xC0, 0x30),
        error_fg_color: ERR,
        window_rounding: 8.0.into(),
        window_shadow: Shadow {
            offset: vec2(8.0, 8.0),
            blur: 16.0,
            spread: 0.0,
            color: Color32::from_rgba_premultiplied(0x00, 0x00, 0x00, 0xC0),
        },
        window_fill: BG,
        panel_fill: BG,
        ..Default::default()
    };

    // Spacing
    style.spacing.item_spacing = vec2(8.0, 6.0);
    style.spacing.window_margin = Margin::same(12.0);
    style.spacing.button_padding = vec2(12.0, 6.0);
    style.spacing.menu_margin = Margin::same(8.0);
    style.spacing.indent = 20.0;
    style.spacing.icon_width = 18.0;
    style.spacing.combo_width = 200.0;
    style.spacing.text_edit_width = 280.0;

    // Interaction
    style.interaction.tooltip_delay = 0.3;
    style.interaction.show_tooltips_only_when_still = false;

    // Fonts — fuentes del sistema cargadas desde disco, con fallback a las
    // embebidas en egui. Insertar un nombre sin datos en `font_data` provoca
    // el panic `No font data found for "<familia>"`, por eso solo se listan
    // las fuentes que realmente se cargaron + las que ya trae egui.
    let mut fonts = FontDefinitions::default();
    install_system_fonts(
        &mut fonts,
        FontFamily::Monospace,
        &MONO_CANDIDATES,
    );
    install_system_fonts(
        &mut fonts,
        FontFamily::Proportional,
        &PROPORTIONAL_CANDIDATES,
    );
    style.text_styles.insert(
        TextStyle::Monospace,
        FontId::new(13.0, FontFamily::Monospace),
    );
    style.text_styles.insert(
        TextStyle::Body,
        FontId::new(14.0, FontFamily::Proportional),
    );
    style.text_styles.insert(
        TextStyle::Button,
        FontId::new(13.0, FontFamily::Proportional),
    );
    style.text_styles.insert(
        TextStyle::Heading,
        FontId::new(22.0, FontFamily::Proportional),
    );
    style.text_styles.insert(
        TextStyle::Small,
        FontId::new(11.0, FontFamily::Monospace),
    );

    ctx.set_style(style);
    ctx.set_fonts(fonts);
}