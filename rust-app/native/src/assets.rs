use egui::{ColorImage, TextureHandle, TextureOptions};
use std::collections::{HashMap, HashSet};
use std::path::PathBuf;

/// Lazy texture cache for champion portraits, item icons and trait glyphs.
pub struct Assets {
    root: Option<PathBuf>,
    champions: HashMap<String, TextureHandle>,
    items: HashMap<String, TextureHandle>,
    traits: HashMap<String, TextureHandle>,
    ui: HashMap<String, TextureHandle>,
    missing: HashSet<String>,
}

impl Assets {
    pub fn new() -> Self {
        Self {
            root: find_assets_dir(),
            champions: HashMap::new(),
            items: HashMap::new(),
            traits: HashMap::new(),
            ui: HashMap::new(),
            missing: HashSet::new(),
        }
    }

    /// Ruta de los assets, si se encontró.
    #[allow(dead_code)]
    pub fn root(&self) -> Option<&PathBuf> {
        self.root.as_ref()
    }

    pub fn champion(&mut self, ctx: &egui::Context, slug: &str) -> Option<TextureHandle> {
        if let Some(handle) = self.champions.get(slug) {
            return Some(handle.clone());
        }
        let key = format!("champ:{slug}");
        if self.missing.contains(&key) {
            return None;
        }
        let path = self
            .root
            .as_ref()?
            .join("champions")
            .join(format!("{slug}.png"));
        match load_image_texture(ctx, &key, &path) {
            Some(handle) => {
                self.champions.insert(slug.to_string(), handle.clone());
                Some(handle)
            }
            None => {
                self.missing.insert(key);
                None
            }
        }
    }

    pub fn item(&mut self, ctx: &egui::Context, slug: &str) -> Option<TextureHandle> {
        if let Some(handle) = self.items.get(slug) {
            return Some(handle.clone());
        }
        let key = format!("item:{slug}");
        if self.missing.contains(&key) {
            return None;
        }
        let path = self
            .root
            .as_ref()?
            .join("items")
            .join(format!("{slug}.png"));
        match load_image_texture(ctx, &key, &path) {
            Some(handle) => {
                self.items.insert(slug.to_string(), handle.clone());
                Some(handle)
            }
            None => {
                self.missing.insert(key);
                None
            }
        }
    }

    /// Fondo de interfaz (banner, arte del sidebar) desde `assets/ui`.
    pub fn ui_image(&mut self, ctx: &egui::Context, name: &str) -> Option<TextureHandle> {
        if let Some(handle) = self.ui.get(name) {
            return Some(handle.clone());
        }
        let key = format!("ui:{name}");
        if self.missing.contains(&key) {
            return None;
        }
        let ui_dir = self.root.as_ref()?.join("ui");
        let png = ui_dir.join(format!("{name}.png"));
        let path = if png.is_file() {
            png
        } else {
            ui_dir.join(format!("{name}.jpg"))
        };
        match load_image_texture(ctx, &key, &path) {
            Some(handle) => {
                self.ui.insert(name.to_string(), handle.clone());
                ctx.request_repaint();
                Some(handle)
            }
            None => {
                self.missing.insert(key);
                None
            }
        }
    }

    pub fn trait_icon(&mut self, ctx: &egui::Context, slug: &str) -> Option<TextureHandle> {
        if let Some(handle) = self.traits.get(slug) {
            return Some(handle.clone());
        }
        let key = format!("trait:{slug}");
        if self.missing.contains(&key) {
            return None;
        }
        let path = self
            .root
            .as_ref()?
            .join("traits")
            .join(format!("{slug}.svg"));
        match load_svg_texture(ctx, &key, &path, 96.0) {
            Some(handle) => {
                self.traits.insert(slug.to_string(), handle.clone());
                Some(handle)
            }
            None => {
                self.missing.insert(key);
                None
            }
        }
    }
}

fn load_image_texture(ctx: &egui::Context, name: &str, path: &PathBuf) -> Option<TextureHandle> {
    let bytes = std::fs::read(path).ok()?;
    let image = image::load_from_memory(&bytes).ok()?.to_rgba8();
    let size = [image.width() as usize, image.height() as usize];
    let color = ColorImage::from_rgba_unmultiplied(size, image.as_raw());
    Some(ctx.load_texture(name, color, TextureOptions::LINEAR))
}

fn load_svg_texture(
    ctx: &egui::Context,
    name: &str,
    path: &PathBuf,
    target: f32,
) -> Option<TextureHandle> {
    let bytes = std::fs::read(path).ok()?;
    let options = resvg::usvg::Options::default();
    let tree = resvg::usvg::Tree::from_data(&bytes, &options).ok()?;
    let size = tree.size();
    let width = size.width().max(1.0);
    let height = size.height().max(1.0);
    let scale = (target / width.max(height)).max(0.01);
    let w = ((width * scale).ceil() as u32).max(1);
    let h = ((height * scale).ceil() as u32).max(1);
    let mut pixmap = resvg::tiny_skia::Pixmap::new(w, h)?;
    resvg::render(
        &tree,
        resvg::tiny_skia::Transform::from_scale(scale, scale),
        &mut pixmap.as_mut(),
    );
    let color = ColorImage::from_rgba_premultiplied([w as usize, h as usize], pixmap.data());
    Some(ctx.load_texture(name, color, TextureOptions::LINEAR))
}

fn find_assets_dir() -> Option<PathBuf> {
    if let Some(value) = std::env::var_os("HEXFORGE_ASSETS") {
        let path = PathBuf::from(value);
        if path.join("champions").is_dir() {
            return Some(path);
        }
    }

    let mut candidates: Vec<PathBuf> = Vec::new();

    if let Ok(exe) = std::env::current_exe() {
        let mut dir = exe.parent().map(|p| p.to_path_buf());
        while let Some(current) = dir {
            candidates.push(current.join("assets"));
            dir = current.parent().map(|p| p.to_path_buf());
        }
    }

    if let Ok(cwd) = std::env::current_dir() {
        let mut dir = Some(cwd);
        while let Some(current) = dir {
            candidates.push(current.join("assets"));
            dir = current.parent().map(|p| p.to_path_buf());
        }
    }

    candidates
        .into_iter()
        .find(|path| path.join("champions").is_dir())
}

/// Icono de ventana (task bar) a partir del isotipo del sidebar.
pub fn window_icon() -> Option<egui::IconData> {
    let root = find_assets_dir()?;
    let path = root.join("ui").join("logo.png");
    let image = image::open(&path).ok()?.into_rgba8();
    let (width, height) = image.dimensions();
    Some(egui::IconData {
        rgba: image.into_raw(),
        width,
        height,
    })
}
