use egui::epaint::Vertex;
use egui::{Color32, Mesh, Painter, Pos2, Rect, Shape, Stroke, TextureId, Vec2};

/// Hexagon used by the HTML: pointy top/bottom, flat sides.
pub fn points(rect: Rect) -> [Pos2; 6] {
    let t = rect.top();
    let b = rect.bottom();
    let l = rect.left();
    let r = rect.right();
    let cx = rect.center().x;
    let q1 = t + rect.height() * 0.25;
    let q3 = t + rect.height() * 0.75;
    [
        Pos2::new(cx, t),
        Pos2::new(r, q1),
        Pos2::new(r, q3),
        Pos2::new(cx, b),
        Pos2::new(l, q3),
        Pos2::new(l, q1),
    ]
}

pub fn fill(painter: &Painter, rect: Rect, color: Color32) {
    painter.add(Shape::convex_polygon(
        points(rect).to_vec(),
        color,
        Stroke::NONE,
    ));
}

pub fn stroke(painter: &Painter, rect: Rect, stroke: Stroke) {
    painter.add(Shape::closed_line(points(rect).to_vec(), stroke));
}

/// Vertical-ish gradient, like the CSS `linear-gradient(165deg, ...)`.
pub fn gradient(painter: &Painter, rect: Rect, top: Color32, bottom: Color32) {
    let pts = points(rect);
    let mut mesh = Mesh::default();
    mesh.vertices.push(Vertex {
        pos: rect.center(),
        uv: egui::epaint::WHITE_UV,
        color: mix(top, bottom, 0.5),
    });
    for p in pts {
        let ty = ((p.y - rect.top()) / rect.height().max(1.0)).clamp(0.0, 1.0);
        let tx = ((p.x - rect.left()) / rect.width().max(1.0)).clamp(0.0, 1.0);
        mesh.vertices.push(Vertex {
            pos: p,
            uv: egui::epaint::WHITE_UV,
            color: mix(top, bottom, ty * 0.85 + tx * 0.15),
        });
    }
    for i in 0..6 {
        mesh.add_triangle(0, 1 + i as u32, 1 + ((i + 1) % 6) as u32);
    }
    painter.add(Shape::mesh(mesh));
}

/// Draw a texture clipped to the hexagon, emulating `object-fit: cover`.
pub fn image(
    painter: &Painter,
    texture: TextureId,
    rect: Rect,
    cover_scale: f32,
    tint: Color32,
) {
    if rect.width() <= 0.0 || rect.height() <= 0.0 {
        return;
    }
    let aspect = (rect.width() / rect.height()).clamp(0.2, 1.0);
    let visible = (aspect / cover_scale.max(1.0)).clamp(0.2, 1.0);
    let pad_x = (1.0 - visible) * 0.5;

    let uv = |p: Pos2| {
        Pos2::new(
            pad_x + ((p.x - rect.left()) / rect.width()) * visible,
            (p.y - rect.top()) / rect.height(),
        )
    };

    let mut mesh = Mesh::with_texture(texture);
    mesh.vertices.push(Vertex {
        pos: rect.center(),
        uv: Pos2::new(0.5, 0.5),
        color: tint,
    });
    for p in points(rect) {
        mesh.vertices.push(Vertex {
            pos: p,
            uv: uv(p),
            color: tint,
        });
    }
    for i in 0..6 {
        mesh.add_triangle(0, 1 + i as u32, 1 + ((i + 1) % 6) as u32);
    }
    painter.add(Shape::mesh(mesh));
}

pub fn mix(a: Color32, b: Color32, t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    let lerp = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t).round() as u8;
    Color32::from_rgba_unmultiplied(
        lerp(a.r(), b.r()),
        lerp(a.g(), b.g()),
        lerp(a.b(), b.b()),
        lerp(a.a(), b.a()),
    )
}

/// Staggered 7x4 hex grid, matching the CSS translates on rows 1 and 3.
pub struct HexGrid {
    pub cell_w: f32,
    pub cell_h: f32,
    pub gap: f32,
    pub x0: f32,
    pub y0: f32,
    pub offset: f32,
}

impl HexGrid {
    pub fn new(avail_w: f32, gap: f32, aspect: f32, max_cell_w: f32) -> Self {
        // total width = 7*cw + 6*gap + (cw/2 + gap/2)
        let cell_w = ((avail_w - gap * 6.5) / 7.5).clamp(18.0, max_cell_w);
        let cell_h = cell_w / aspect.max(0.1);
        let offset = cell_w * 0.5 + gap * 0.5;
        Self {
            cell_w,
            cell_h,
            gap,
            x0: 0.0,
            y0: 0.0,
            offset,
        }
    }

    pub fn width(&self) -> f32 {
        self.cell_w * 7.0 + self.gap * 6.0 + self.offset
    }

    pub fn height(&self) -> f32 {
        self.cell_h * 4.0 + self.gap * 3.0
    }

    pub fn place(&mut self, center_x: f32, top: f32) {
        self.x0 = center_x - self.width() * 0.5;
        self.y0 = top;
    }

    pub fn rect(&self, index: usize) -> Rect {
        let col = index % 7;
        let row = index / 7;
        let x = self.x0
            + col as f32 * (self.cell_w + self.gap)
            + if row % 2 == 1 { self.offset } else { 0.0 };
        let y = self.y0 + row as f32 * (self.cell_h + self.gap);
        Rect::from_min_size(Pos2::new(x, y), Vec2::new(self.cell_w, self.cell_h))
    }
}
