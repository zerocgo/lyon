use std::borrow::Cow;
use std::sync::Mutex;

use lyon_path::builder::BorderRadii;
use lyon_path::geom::{Angle, Box2D, CubicBezierSegment, QuadraticBezierSegment, point, vector};
#[cfg(feature = "svg")]
use lyon_path::geom::{ArcFlags, SvgArc};
use lyon_path::iterator::PathIterator;
use lyon_path::{PathEvent, Winding};
use lyon_tessellation::{
    BuffersBuilder, FillGeometryBuilder, FillTessellator, FillVertex, GeometryBuilder,
    GeometryBuilderError, StrokeGeometryBuilder, StrokeTessellator, StrokeVertex, VertexBuffers,
    VertexId,
};
#[cfg(feature = "svg")]
use svgtypes::{PathParser, PathSegment};

#[scarf::bridge]
#[allow(clippy::needless_pass_by_value)]
pub mod lyon {
    use super::{
        Angle, BorderRadii, Box2D, BuffersBuilder, Cow, CubicBezierSegment, FillGeometryBuilder,
        FillTessellator, FillVertex, GeometryBuilder, GeometryBuilderError, Mutex, PathEvent,
        PathIterator, QuadraticBezierSegment, StrokeGeometryBuilder, StrokeTessellator,
        StrokeVertex, VertexBuffers, VertexId, Winding, point, vector,
    };
    #[cfg(feature = "svg")]
    use super::{ArcFlags, PathParser, PathSegment, SvgArc};

    #[scarf(pod)]
    #[derive(Debug, Clone, Copy, PartialEq)]
    pub struct Point {
        pub x: f32,
        pub y: f32,
    }

    #[scarf(pod)]
    #[derive(Debug, Clone, Copy, PartialEq)]
    pub struct Vertex {
        pub x: f32,
        pub y: f32,
    }

    #[scarf(pod)]
    #[derive(Debug, Clone, Copy, PartialEq)]
    pub struct NormalVertex {
        pub x: f32,
        pub y: f32,
        pub nx: f32,
        pub ny: f32,
    }

    #[scarf(pod)]
    #[derive(Debug, Clone, Copy, PartialEq)]
    pub struct Transform {
        pub m11: f32,
        pub m12: f32,
        pub m21: f32,
        pub m22: f32,
        pub m31: f32,
        pub m32: f32,
    }

    #[scarf(pod)]
    #[derive(Debug, Clone, Copy, PartialEq)]
    pub struct Rect {
        pub min_x: f32,
        pub min_y: f32,
        pub max_x: f32,
        pub max_y: f32,
    }

    #[scarf(pod)]
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub struct Triangle {
        pub i0: u32,
        pub i1: u32,
        pub i2: u32,
    }

    #[scarf(pod)]
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub struct MeshCounts {
        pub vertices: usize,
        pub triangles: usize,
    }

    #[scarf(export)]
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum FillRule {
        EvenOdd,
        NonZero,
    }

    #[scarf(export)]
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum LineCap {
        Butt,
        Square,
        Round,
    }

    #[scarf(export)]
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum LineJoin {
        Miter,
        MiterClip,
        Round,
        Bevel,
    }

    #[scarf(record)]
    #[derive(Debug, Clone, Copy, PartialEq)]
    pub struct FillOptions {
        pub tolerance: f32,
        pub fill_rule: FillRule,
    }

    #[scarf(record)]
    #[derive(Debug, Clone, PartialEq)]
    pub struct StrokeOptions {
        pub line_width: f32,
        pub tolerance: f32,
        pub line_cap: LineCap,
        pub line_join: LineJoin,
        pub miter_limit: f32,
        pub dash: Vec<f32>,
        pub dash_offset: f32,
    }

    #[scarf(record)]
    #[derive(Debug, Clone, PartialEq)]
    pub struct Mesh {
        pub vertices: Vec<Vertex>,
        pub triangles: Vec<Triangle>,
    }

    #[scarf(record)]
    #[derive(Debug, Clone, PartialEq)]
    pub struct NormalMesh {
        pub vertices: Vec<NormalVertex>,
        pub triangles: Vec<Triangle>,
    }

    #[scarf(export)]
    #[derive(Debug, Clone, PartialEq, Eq)]
    pub enum LyonError {
        Tessellation(String),
        InvalidPath(String),
        BuilderConsumed,
        BufferTooSmall {
            need_vertices: usize,
            need_triangles: usize,
        },
    }

    struct BuilderState {
        inner: lyon_path::path::Builder,
        in_subpath: bool,
    }

    #[scarf(object)]
    pub struct PathBuilder {
        state: Mutex<Option<BuilderState>>,
    }

    #[scarf(object)]
    pub struct Path {
        inner: lyon_path::Path,
    }

    impl Point {
        fn to_lyon(self) -> lyon_path::math::Point {
            point(self.x, self.y)
        }
    }

    fn to_fill_options(opts: FillOptions) -> lyon_tessellation::FillOptions {
        let tolerance = if opts.tolerance > 0.0 && opts.tolerance.is_finite() {
            opts.tolerance
        } else {
            lyon_tessellation::FillOptions::DEFAULT_TOLERANCE
        };
        let rule = match opts.fill_rule {
            FillRule::EvenOdd => lyon_tessellation::FillRule::EvenOdd,
            FillRule::NonZero => lyon_tessellation::FillRule::NonZero,
        };
        lyon_tessellation::FillOptions::tolerance(tolerance).with_fill_rule(rule)
    }

    fn stroke_tolerance(opts: &StrokeOptions) -> f32 {
        if opts.tolerance > 0.0 && opts.tolerance.is_finite() {
            opts.tolerance
        } else {
            lyon_tessellation::StrokeOptions::DEFAULT_TOLERANCE
        }
    }

    fn to_stroke_options(opts: &StrokeOptions) -> lyon_tessellation::StrokeOptions {
        let line_width = if opts.line_width > 0.0 && opts.line_width.is_finite() {
            opts.line_width
        } else {
            lyon_tessellation::StrokeOptions::DEFAULT_LINE_WIDTH
        };
        let tolerance = stroke_tolerance(opts);
        let miter_limit = if opts.miter_limit > 0.0 && opts.miter_limit.is_finite() {
            opts.miter_limit
        } else {
            lyon_tessellation::StrokeOptions::DEFAULT_MITER_LIMIT
        };
        let cap = match opts.line_cap {
            LineCap::Butt => lyon_tessellation::LineCap::Butt,
            LineCap::Square => lyon_tessellation::LineCap::Square,
            LineCap::Round => lyon_tessellation::LineCap::Round,
        };
        let join = match opts.line_join {
            LineJoin::Miter => lyon_tessellation::LineJoin::Miter,
            LineJoin::MiterClip => lyon_tessellation::LineJoin::MiterClip,
            LineJoin::Round => lyon_tessellation::LineJoin::Round,
            LineJoin::Bevel => lyon_tessellation::LineJoin::Bevel,
        };
        lyon_tessellation::StrokeOptions::tolerance(tolerance)
            .with_line_width(line_width)
            .with_line_cap(cap)
            .with_line_join(join)
            .with_miter_limit(miter_limit)
    }

    fn dash_path(
        path: &lyon_path::Path,
        dash: &[f32],
        dash_offset: f32,
        tolerance: f32,
    ) -> Option<lyon_path::Path> {
        const EPS: f32 = 1e-6;
        if dash.is_empty() || dash.iter().any(|&v| !v.is_finite() || v < 0.0) {
            return None;
        }
        let mut pattern = Vec::with_capacity(if dash.len().is_multiple_of(2) {
            dash.len()
        } else {
            dash.len() * 2
        });
        pattern.extend_from_slice(dash);
        if !dash.len().is_multiple_of(2) {
            pattern.extend_from_slice(dash);
        }
        let pattern_len: f32 = pattern.iter().sum();
        if !pattern_len.is_finite() || pattern_len <= EPS || !pattern.iter().any(|&v| v > EPS) {
            return None;
        }

        let initial_offset = if dash_offset.is_finite() {
            dash_offset.rem_euclid(pattern_len)
        } else {
            0.0
        };

        let init_state = || -> (usize, f32, bool) {
            let mut offset = initial_offset;
            let mut idx = 0usize;
            let mut drawing = true;
            for _ in 0..pattern.len() * 2 {
                let len = pattern[idx];
                if len <= EPS {
                    idx = (idx + 1) % pattern.len();
                    drawing = !drawing;
                    continue;
                }
                if offset < len - EPS {
                    return (idx, len - offset, drawing);
                }
                offset = (offset - len).max(0.0);
                idx = (idx + 1) % pattern.len();
                drawing = !drawing;
            }
            for (i, &len) in pattern.iter().enumerate() {
                if len > EPS {
                    return (i, len, i.is_multiple_of(2));
                }
            }
            (0, pattern[0], true)
        };

        let advance_pattern = |dash_idx: &mut usize, remaining: &mut f32, drawing: &mut bool| {
            for _ in 0..pattern.len() {
                *dash_idx = (*dash_idx + 1) % pattern.len();
                *drawing = !*drawing;
                *remaining = pattern[*dash_idx];
                if *remaining > EPS {
                    return;
                }
            }
        };

        let emit_segment = |builder: &mut lyon_path::path::Builder,
                            from: lyon_path::math::Point,
                            to: lyon_path::math::Point,
                            dash_idx: &mut usize,
                            remaining: &mut f32,
                            drawing: &mut bool,
                            in_dash_subpath: &mut bool| {
            let seg_len = (to - from).length();
            if !seg_len.is_finite() || seg_len <= EPS {
                return;
            }
            let mut pos = 0.0_f32;
            while pos < seg_len - EPS {
                let step = remaining.min(seg_len - pos);
                let t0 = pos / seg_len;
                let t1 = (pos + step) / seg_len;
                let p0 = from.lerp(to, t0);
                let p1 = from.lerp(to, t1);
                if *drawing {
                    if !*in_dash_subpath {
                        builder.begin(p0);
                        *in_dash_subpath = true;
                    }
                    builder.line_to(p1);
                }
                pos += step;
                *remaining -= step;
                if *remaining <= EPS {
                    if *drawing && *in_dash_subpath {
                        builder.end(false);
                        *in_dash_subpath = false;
                    }
                    advance_pattern(dash_idx, remaining, drawing);
                }
            }
        };

        let mut builder = lyon_path::Path::builder();
        let mut dash_idx = 0usize;
        let mut remaining = 0.0_f32;
        let mut drawing = true;
        let mut in_dash_subpath = false;

        for event in path.iter().flattened(tolerance) {
            match event {
                PathEvent::Begin { .. } => {
                    if in_dash_subpath {
                        builder.end(false);
                        in_dash_subpath = false;
                    }
                    (dash_idx, remaining, drawing) = init_state();
                }
                PathEvent::Line { from, to } => {
                    emit_segment(
                        &mut builder,
                        from,
                        to,
                        &mut dash_idx,
                        &mut remaining,
                        &mut drawing,
                        &mut in_dash_subpath,
                    );
                }
                PathEvent::End { last, first, close } => {
                    if close {
                        emit_segment(
                            &mut builder,
                            last,
                            first,
                            &mut dash_idx,
                            &mut remaining,
                            &mut drawing,
                            &mut in_dash_subpath,
                        );
                    }
                    if in_dash_subpath {
                        builder.end(false);
                        in_dash_subpath = false;
                    }
                }
                PathEvent::Quadratic { .. } | PathEvent::Cubic { .. } => {}
            }
        }
        if in_dash_subpath {
            builder.end(false);
        }

        Some(builder.build())
    }

    fn prepare_stroke_path<'a>(
        path: &'a lyon_path::Path,
        opts: &StrokeOptions,
    ) -> Cow<'a, lyon_path::Path> {
        if let Some(dashed) = dash_path(path, &opts.dash, opts.dash_offset, stroke_tolerance(opts))
        {
            Cow::Owned(dashed)
        } else {
            Cow::Borrowed(path)
        }
    }

    fn path_bounding_box(path: &lyon_path::Path) -> Rect {
        let mut min_x = f32::INFINITY;
        let mut min_y = f32::INFINITY;
        let mut max_x = f32::NEG_INFINITY;
        let mut max_y = f32::NEG_INFINITY;
        let mut has_points = false;

        let mut include = |p: lyon_path::math::Point| {
            min_x = min_x.min(p.x);
            min_y = min_y.min(p.y);
            max_x = max_x.max(p.x);
            max_y = max_y.max(p.y);
            has_points = true;
        };

        for event in path.iter() {
            match event {
                PathEvent::Begin { at } => include(at),
                PathEvent::Line { from, to } => {
                    include(from);
                    include(to);
                }
                PathEvent::Quadratic { from, ctrl, to } => {
                    let bbox = QuadraticBezierSegment { from, ctrl, to }.bounding_box();
                    include(bbox.min);
                    include(bbox.max);
                }
                PathEvent::Cubic {
                    from,
                    ctrl1,
                    ctrl2,
                    to,
                } => {
                    let bbox = CubicBezierSegment {
                        from,
                        ctrl1,
                        ctrl2,
                        to,
                    }
                    .bounding_box();
                    include(bbox.min);
                    include(bbox.max);
                }
                PathEvent::End { last, first, .. } => {
                    include(last);
                    include(first);
                }
            }
        }

        if !has_points {
            return Rect {
                min_x: 0.0,
                min_y: 0.0,
                max_x: 0.0,
                max_y: 0.0,
            };
        }

        Rect {
            min_x,
            min_y,
            max_x,
            max_y,
        }
    }

    struct SliceGeometryBuilder<'a, V> {
        vertices: &'a mut [V],
        triangles: &'a mut [Triangle],
        vertex_count: usize,
        triangle_count: usize,
    }

    impl<'a, V> SliceGeometryBuilder<'a, V> {
        fn new(vertices: &'a mut [V], triangles: &'a mut [Triangle]) -> Self {
            Self {
                vertices,
                triangles,
                vertex_count: 0,
                triangle_count: 0,
            }
        }

        fn push_vertex(&mut self, vertex: V) -> Result<VertexId, GeometryBuilderError> {
            let idx = self.vertex_count;
            let Ok(id) = u32::try_from(idx) else {
                return Err(GeometryBuilderError::TooManyVertices);
            };
            self.vertex_count = idx + 1;
            if let Some(slot) = self.vertices.get_mut(idx) {
                *slot = vertex;
            }
            Ok(VertexId(id))
        }

        fn finish(self) -> Result<MeshCounts, LyonError> {
            if self.vertex_count > self.vertices.len() || self.triangle_count > self.triangles.len()
            {
                return Err(LyonError::BufferTooSmall {
                    need_vertices: self.vertex_count,
                    need_triangles: self.triangle_count,
                });
            }
            Ok(MeshCounts {
                vertices: self.vertex_count,
                triangles: self.triangle_count,
            })
        }
    }

    impl<V> GeometryBuilder for SliceGeometryBuilder<'_, V> {
        fn add_triangle(&mut self, a: VertexId, b: VertexId, c: VertexId) {
            let idx = self.triangle_count;
            self.triangle_count = idx + 1;
            if let Some(slot) = self.triangles.get_mut(idx) {
                *slot = Triangle {
                    i0: a.0,
                    i1: b.0,
                    i2: c.0,
                };
            }
        }
    }

    impl FillGeometryBuilder for SliceGeometryBuilder<'_, Vertex> {
        fn add_fill_vertex(
            &mut self,
            vertex: FillVertex<'_>,
        ) -> Result<VertexId, GeometryBuilderError> {
            let pos = vertex.position();
            self.push_vertex(Vertex { x: pos.x, y: pos.y })
        }
    }

    impl StrokeGeometryBuilder for SliceGeometryBuilder<'_, Vertex> {
        fn add_stroke_vertex(
            &mut self,
            vertex: StrokeVertex<'_, '_>,
        ) -> Result<VertexId, GeometryBuilderError> {
            let pos = vertex.position();
            self.push_vertex(Vertex { x: pos.x, y: pos.y })
        }
    }

    impl StrokeGeometryBuilder for SliceGeometryBuilder<'_, NormalVertex> {
        fn add_stroke_vertex(
            &mut self,
            vertex: StrokeVertex<'_, '_>,
        ) -> Result<VertexId, GeometryBuilderError> {
            let pos = vertex.position();
            let normal = vertex.normal();
            self.push_vertex(NormalVertex {
                x: pos.x,
                y: pos.y,
                nx: normal.x,
                ny: normal.y,
            })
        }
    }

    fn indices_to_triangles(indices: &[u32]) -> Vec<Triangle> {
        indices
            .as_chunks::<3>()
            .0
            .iter()
            .map(|tri| Triangle {
                i0: tri[0],
                i1: tri[1],
                i2: tri[2],
            })
            .collect()
    }

    fn buffers_to_mesh(buffers: VertexBuffers<Vertex, u32>) -> Mesh {
        let triangles = indices_to_triangles(&buffers.indices);
        Mesh {
            vertices: buffers.vertices,
            triangles,
        }
    }

    fn buffers_to_normal_mesh(buffers: VertexBuffers<NormalVertex, u32>) -> NormalMesh {
        let triangles = indices_to_triangles(&buffers.indices);
        NormalMesh {
            vertices: buffers.vertices,
            triangles,
        }
    }

    fn fill_path(path: &lyon_path::Path, opts: FillOptions) -> Result<Mesh, LyonError> {
        let mut buffers: VertexBuffers<Vertex, u32> = VertexBuffers::new();
        let mut tessellator = FillTessellator::new();
        tessellator
            .tessellate_path(
                path,
                &to_fill_options(opts),
                &mut BuffersBuilder::new(&mut buffers, |v: FillVertex<'_>| {
                    let pos = v.position();
                    Vertex { x: pos.x, y: pos.y }
                }),
            )
            .map_err(|err| LyonError::Tessellation(err.to_string()))?;
        Ok(buffers_to_mesh(buffers))
    }

    fn stroke_path(path: &lyon_path::Path, opts: &StrokeOptions) -> Result<Mesh, LyonError> {
        let stroke_target = prepare_stroke_path(path, opts);
        let mut buffers: VertexBuffers<Vertex, u32> = VertexBuffers::new();
        let mut tessellator = StrokeTessellator::new();
        tessellator
            .tessellate_path(
                stroke_target.as_ref(),
                &to_stroke_options(opts),
                &mut BuffersBuilder::new(&mut buffers, |v: StrokeVertex<'_, '_>| {
                    let pos = v.position();
                    Vertex { x: pos.x, y: pos.y }
                }),
            )
            .map_err(|err| LyonError::Tessellation(err.to_string()))?;
        Ok(buffers_to_mesh(buffers))
    }

    fn stroke_path_with_normals(
        path: &lyon_path::Path,
        opts: &StrokeOptions,
    ) -> Result<NormalMesh, LyonError> {
        let stroke_target = prepare_stroke_path(path, opts);
        let mut buffers: VertexBuffers<NormalVertex, u32> = VertexBuffers::new();
        let mut tessellator = StrokeTessellator::new();
        tessellator
            .tessellate_path(
                stroke_target.as_ref(),
                &to_stroke_options(opts),
                &mut BuffersBuilder::new(&mut buffers, |v: StrokeVertex<'_, '_>| {
                    let pos = v.position();
                    let normal = v.normal();
                    NormalVertex {
                        x: pos.x,
                        y: pos.y,
                        nx: normal.x,
                        ny: normal.y,
                    }
                }),
            )
            .map_err(|err| LyonError::Tessellation(err.to_string()))?;
        Ok(buffers_to_normal_mesh(buffers))
    }

    #[cfg(feature = "svg")]
    fn parse_svg_path(d: &str) -> Result<lyon_path::Path, LyonError> {
        let mut builder = lyon_path::Path::builder();
        let mut current = point(0.0_f32, 0.0_f32);
        let mut first = current;
        let mut in_subpath = false;
        let mut last_cubic_ctrl: Option<lyon_path::math::Point> = None;
        let mut last_quad_ctrl: Option<lyon_path::math::Point> = None;

        for segment in PathParser::from(d) {
            let segment = segment.map_err(|err| LyonError::InvalidPath(err.to_string()))?;
            match segment {
                PathSegment::MoveTo { abs, x, y } => {
                    if in_subpath {
                        builder.end(false);
                    }
                    let target = if abs {
                        point(x as f32, y as f32)
                    } else {
                        current + vector(x as f32, y as f32)
                    };
                    builder.begin(target);
                    current = target;
                    first = target;
                    in_subpath = true;
                    last_cubic_ctrl = None;
                    last_quad_ctrl = None;
                }
                PathSegment::LineTo { abs, x, y } => {
                    if !in_subpath {
                        builder.begin(current);
                        first = current;
                        in_subpath = true;
                    }
                    let target = if abs {
                        point(x as f32, y as f32)
                    } else {
                        current + vector(x as f32, y as f32)
                    };
                    builder.line_to(target);
                    current = target;
                    last_cubic_ctrl = None;
                    last_quad_ctrl = None;
                }
                PathSegment::HorizontalLineTo { abs, x } => {
                    if !in_subpath {
                        builder.begin(current);
                        first = current;
                        in_subpath = true;
                    }
                    let target = if abs {
                        point(x as f32, current.y)
                    } else {
                        point(current.x + x as f32, current.y)
                    };
                    builder.line_to(target);
                    current = target;
                    last_cubic_ctrl = None;
                    last_quad_ctrl = None;
                }
                PathSegment::VerticalLineTo { abs, y } => {
                    if !in_subpath {
                        builder.begin(current);
                        first = current;
                        in_subpath = true;
                    }
                    let target = if abs {
                        point(current.x, y as f32)
                    } else {
                        point(current.x, current.y + y as f32)
                    };
                    builder.line_to(target);
                    current = target;
                    last_cubic_ctrl = None;
                    last_quad_ctrl = None;
                }
                PathSegment::CurveTo {
                    abs,
                    x1,
                    y1,
                    x2,
                    y2,
                    x,
                    y,
                } => {
                    if !in_subpath {
                        builder.begin(current);
                        first = current;
                        in_subpath = true;
                    }
                    let (c1, c2, to) = if abs {
                        (
                            point(x1 as f32, y1 as f32),
                            point(x2 as f32, y2 as f32),
                            point(x as f32, y as f32),
                        )
                    } else {
                        (
                            current + vector(x1 as f32, y1 as f32),
                            current + vector(x2 as f32, y2 as f32),
                            current + vector(x as f32, y as f32),
                        )
                    };
                    builder.cubic_bezier_to(c1, c2, to);
                    current = to;
                    last_cubic_ctrl = Some(c2);
                    last_quad_ctrl = None;
                }
                PathSegment::SmoothCurveTo { abs, x2, y2, x, y } => {
                    if !in_subpath {
                        builder.begin(current);
                        first = current;
                        in_subpath = true;
                    }
                    let c1 = match last_cubic_ctrl {
                        Some(prev) => current + (current - prev),
                        None => current,
                    };
                    let (c2, to) = if abs {
                        (point(x2 as f32, y2 as f32), point(x as f32, y as f32))
                    } else {
                        (
                            current + vector(x2 as f32, y2 as f32),
                            current + vector(x as f32, y as f32),
                        )
                    };
                    builder.cubic_bezier_to(c1, c2, to);
                    current = to;
                    last_cubic_ctrl = Some(c2);
                    last_quad_ctrl = None;
                }
                PathSegment::Quadratic { abs, x1, y1, x, y } => {
                    if !in_subpath {
                        builder.begin(current);
                        first = current;
                        in_subpath = true;
                    }
                    let (c, to) = if abs {
                        (point(x1 as f32, y1 as f32), point(x as f32, y as f32))
                    } else {
                        (
                            current + vector(x1 as f32, y1 as f32),
                            current + vector(x as f32, y as f32),
                        )
                    };
                    builder.quadratic_bezier_to(c, to);
                    current = to;
                    last_quad_ctrl = Some(c);
                    last_cubic_ctrl = None;
                }
                PathSegment::SmoothQuadratic { abs, x, y } => {
                    if !in_subpath {
                        builder.begin(current);
                        first = current;
                        in_subpath = true;
                    }
                    let c = match last_quad_ctrl {
                        Some(prev) => current + (current - prev),
                        None => current,
                    };
                    let to = if abs {
                        point(x as f32, y as f32)
                    } else {
                        current + vector(x as f32, y as f32)
                    };
                    builder.quadratic_bezier_to(c, to);
                    current = to;
                    last_quad_ctrl = Some(c);
                    last_cubic_ctrl = None;
                }
                PathSegment::EllipticalArc {
                    abs,
                    rx,
                    ry,
                    x_axis_rotation,
                    large_arc,
                    sweep,
                    x,
                    y,
                } => {
                    if !in_subpath {
                        builder.begin(current);
                        first = current;
                        in_subpath = true;
                    }
                    let to = if abs {
                        point(x as f32, y as f32)
                    } else {
                        current + vector(x as f32, y as f32)
                    };
                    let arc = SvgArc {
                        from: current,
                        to,
                        radii: vector(rx as f32, ry as f32),
                        x_rotation: Angle::degrees(x_axis_rotation as f32),
                        flags: ArcFlags { large_arc, sweep },
                    };
                    arc.for_each_quadratic_bezier(&mut |q| {
                        builder.quadratic_bezier_to(q.ctrl, q.to);
                    });
                    current = to;
                    last_cubic_ctrl = None;
                    last_quad_ctrl = None;
                }
                PathSegment::ClosePath { .. } => {
                    if in_subpath {
                        builder.end(true);
                        in_subpath = false;
                        current = first;
                    }
                    last_cubic_ctrl = None;
                    last_quad_ctrl = None;
                }
            }
        }

        if in_subpath {
            builder.end(false);
        }
        Ok(builder.build())
    }

    #[cfg(not(feature = "svg"))]
    fn parse_svg_path(_d: &str) -> Result<lyon_path::Path, LyonError> {
        Err(LyonError::InvalidPath(
            "zerocgo-lyon built without `svg` feature".to_string(),
        ))
    }

    impl PathBuilder {
        #[scarf(export)]
        pub fn new() -> Self {
            Self {
                state: Mutex::new(Some(BuilderState {
                    inner: lyon_path::Path::builder(),
                    in_subpath: false,
                })),
            }
        }

        #[scarf(export)]
        pub fn begin(&self, at: Point) -> Result<(), LyonError> {
            let mut guard = self.state.lock().unwrap_or_else(|e| e.into_inner());
            let Some(state) = guard.as_mut() else {
                return Err(LyonError::BuilderConsumed);
            };
            if state.in_subpath {
                return Err(LyonError::InvalidPath(
                    "sub-path already open; call end before begin".to_string(),
                ));
            }
            state.inner.begin(at.to_lyon());
            state.in_subpath = true;
            Ok(())
        }

        #[scarf(export)]
        pub fn line_to(&self, to: Point) -> Result<(), LyonError> {
            let mut guard = self.state.lock().unwrap_or_else(|e| e.into_inner());
            let Some(state) = guard.as_mut() else {
                return Err(LyonError::BuilderConsumed);
            };
            if !state.in_subpath {
                return Err(LyonError::InvalidPath(
                    "no open sub-path; call begin first".to_string(),
                ));
            }
            state.inner.line_to(to.to_lyon());
            Ok(())
        }

        #[scarf(export)]
        pub fn quadratic_bezier_to(&self, ctrl: Point, to: Point) -> Result<(), LyonError> {
            let mut guard = self.state.lock().unwrap_or_else(|e| e.into_inner());
            let Some(state) = guard.as_mut() else {
                return Err(LyonError::BuilderConsumed);
            };
            if !state.in_subpath {
                return Err(LyonError::InvalidPath(
                    "no open sub-path; call begin first".to_string(),
                ));
            }
            state
                .inner
                .quadratic_bezier_to(ctrl.to_lyon(), to.to_lyon());
            Ok(())
        }

        #[scarf(export)]
        pub fn cubic_bezier_to(
            &self,
            ctrl1: Point,
            ctrl2: Point,
            to: Point,
        ) -> Result<(), LyonError> {
            let mut guard = self.state.lock().unwrap_or_else(|e| e.into_inner());
            let Some(state) = guard.as_mut() else {
                return Err(LyonError::BuilderConsumed);
            };
            if !state.in_subpath {
                return Err(LyonError::InvalidPath(
                    "no open sub-path; call begin first".to_string(),
                ));
            }
            state
                .inner
                .cubic_bezier_to(ctrl1.to_lyon(), ctrl2.to_lyon(), to.to_lyon());
            Ok(())
        }

        #[scarf(export)]
        pub fn end(&self, close: bool) -> Result<(), LyonError> {
            let mut guard = self.state.lock().unwrap_or_else(|e| e.into_inner());
            let Some(state) = guard.as_mut() else {
                return Err(LyonError::BuilderConsumed);
            };
            if !state.in_subpath {
                return Err(LyonError::InvalidPath(
                    "no open sub-path to end".to_string(),
                ));
            }
            state.inner.end(close);
            state.in_subpath = false;
            Ok(())
        }

        #[scarf(export)]
        pub fn add_rect(&self, x: f32, y: f32, width: f32, height: f32) -> Result<(), LyonError> {
            let mut guard = self.state.lock().unwrap_or_else(|e| e.into_inner());
            let Some(state) = guard.as_mut() else {
                return Err(LyonError::BuilderConsumed);
            };
            if state.in_subpath {
                return Err(LyonError::InvalidPath(
                    "close current sub-path before adding primitives".to_string(),
                ));
            }
            let rect = Box2D::new(point(x, y), point(x + width, y + height));
            state.inner.add_rectangle(&rect, Winding::Positive);
            Ok(())
        }

        #[scarf(export)]
        #[allow(clippy::too_many_arguments)]
        pub fn add_rounded_rect(
            &self,
            x: f32,
            y: f32,
            width: f32,
            height: f32,
            top_left: f32,
            top_right: f32,
            bottom_left: f32,
            bottom_right: f32,
        ) -> Result<(), LyonError> {
            let mut guard = self.state.lock().unwrap_or_else(|e| e.into_inner());
            let Some(state) = guard.as_mut() else {
                return Err(LyonError::BuilderConsumed);
            };
            if state.in_subpath {
                return Err(LyonError::InvalidPath(
                    "close current sub-path before adding primitives".to_string(),
                ));
            }
            let rect = Box2D::new(point(x, y), point(x + width, y + height));
            let radii = BorderRadii {
                top_left,
                top_right,
                bottom_left,
                bottom_right,
            };
            state
                .inner
                .add_rounded_rectangle(&rect, &radii, Winding::Positive);
            Ok(())
        }

        #[scarf(export)]
        pub fn add_circle(&self, center: Point, radius: f32) -> Result<(), LyonError> {
            let mut guard = self.state.lock().unwrap_or_else(|e| e.into_inner());
            let Some(state) = guard.as_mut() else {
                return Err(LyonError::BuilderConsumed);
            };
            if state.in_subpath {
                return Err(LyonError::InvalidPath(
                    "close current sub-path before adding primitives".to_string(),
                ));
            }
            state
                .inner
                .add_circle(center.to_lyon(), radius, Winding::Positive);
            Ok(())
        }

        #[scarf(export)]
        pub fn add_ellipse(
            &self,
            center: Point,
            radii: Point,
            x_rotation_radians: f32,
        ) -> Result<(), LyonError> {
            let mut guard = self.state.lock().unwrap_or_else(|e| e.into_inner());
            let Some(state) = guard.as_mut() else {
                return Err(LyonError::BuilderConsumed);
            };
            if state.in_subpath {
                return Err(LyonError::InvalidPath(
                    "close current sub-path before adding primitives".to_string(),
                ));
            }
            state.inner.add_ellipse(
                center.to_lyon(),
                vector(radii.x, radii.y),
                Angle::radians(x_rotation_radians),
                Winding::Positive,
            );
            Ok(())
        }

        #[scarf(export)]
        pub fn build(&self) -> Result<Path, LyonError> {
            let mut guard = self.state.lock().unwrap_or_else(|e| e.into_inner());
            let Some(mut state) = guard.take() else {
                return Err(LyonError::BuilderConsumed);
            };
            if state.in_subpath {
                state.inner.end(false);
            }
            Ok(Path {
                inner: state.inner.build(),
            })
        }
    }

    impl Path {
        #[scarf(export)]
        pub fn from_svg(d: &str) -> Result<Self, LyonError> {
            Ok(Self {
                inner: parse_svg_path(d)?,
            })
        }

        #[scarf(export)]
        pub fn transformed(&self, t: Transform) -> Self {
            let mat = lyon_path::math::Transform::new(t.m11, t.m12, t.m21, t.m22, t.m31, t.m32);
            Self {
                inner: self.inner.clone().transformed(&mat),
            }
        }

        #[scarf(export)]
        pub fn bounding_box(&self) -> Rect {
            path_bounding_box(&self.inner)
        }

        #[scarf(export)]
        pub fn fill(&self, opts: FillOptions) -> Result<Mesh, LyonError> {
            fill_path(&self.inner, opts)
        }

        #[scarf(export)]
        pub fn stroke(&self, opts: StrokeOptions) -> Result<Mesh, LyonError> {
            stroke_path(&self.inner, &opts)
        }

        #[scarf(export)]
        pub fn stroke_with_normals(&self, opts: StrokeOptions) -> Result<NormalMesh, LyonError> {
            stroke_path_with_normals(&self.inner, &opts)
        }

        #[scarf(export)]
        pub fn fill_into(
            &self,
            opts: FillOptions,
            vertices: &mut [Vertex],
            triangles: &mut [Triangle],
        ) -> Result<MeshCounts, LyonError> {
            let mut builder = SliceGeometryBuilder::new(vertices, triangles);
            let mut tessellator = FillTessellator::new();
            tessellator
                .tessellate_path(&self.inner, &to_fill_options(opts), &mut builder)
                .map_err(|err| LyonError::Tessellation(err.to_string()))?;
            builder.finish()
        }

        #[scarf(export)]
        pub fn stroke_into(
            &self,
            opts: StrokeOptions,
            vertices: &mut [Vertex],
            triangles: &mut [Triangle],
        ) -> Result<MeshCounts, LyonError> {
            let stroke_target = prepare_stroke_path(&self.inner, &opts);
            let mut builder = SliceGeometryBuilder::new(vertices, triangles);
            let mut tessellator = StrokeTessellator::new();
            tessellator
                .tessellate_path(
                    stroke_target.as_ref(),
                    &to_stroke_options(&opts),
                    &mut builder,
                )
                .map_err(|err| LyonError::Tessellation(err.to_string()))?;
            builder.finish()
        }

        #[scarf(export)]
        pub fn stroke_with_normals_into(
            &self,
            opts: StrokeOptions,
            vertices: &mut [NormalVertex],
            triangles: &mut [Triangle],
        ) -> Result<MeshCounts, LyonError> {
            let stroke_target = prepare_stroke_path(&self.inner, &opts);
            let mut builder = SliceGeometryBuilder::new(vertices, triangles);
            let mut tessellator = StrokeTessellator::new();
            tessellator
                .tessellate_path(
                    stroke_target.as_ref(),
                    &to_stroke_options(&opts),
                    &mut builder,
                )
                .map_err(|err| LyonError::Tessellation(err.to_string()))?;
            builder.finish()
        }
    }

    #[scarf(export)]
    pub fn fill_svg(d: &str, opts: FillOptions) -> Result<Mesh, LyonError> {
        let path = parse_svg_path(d)?;
        fill_path(&path, opts)
    }

    #[scarf(export)]
    pub fn stroke_svg(d: &str, opts: StrokeOptions) -> Result<Mesh, LyonError> {
        let path = parse_svg_path(d)?;
        stroke_path(&path, &opts)
    }
}

#[cfg(test)]
mod tests {
    use super::lyon::{
        FillOptions, FillRule, LineCap, LineJoin, LyonError, Mesh, NormalVertex, Path, PathBuilder,
        StrokeOptions, Transform, Triangle, Vertex, stroke_svg,
    };

    fn mesh_area(mesh: &Mesh) -> f32 {
        mesh.triangles
            .iter()
            .map(|tri| {
                let a = mesh.vertices[tri.i0 as usize];
                let b = mesh.vertices[tri.i1 as usize];
                let c = mesh.vertices[tri.i2 as usize];
                0.5 * ((b.x - a.x) * (c.y - a.y) - (c.x - a.x) * (b.y - a.y)).abs()
            })
            .sum()
    }

    fn default_stroke_opts() -> StrokeOptions {
        StrokeOptions {
            line_width: 2.0,
            tolerance: 0.1,
            line_cap: LineCap::Butt,
            line_join: LineJoin::Miter,
            miter_limit: 4.0,
            dash: Vec::new(),
            dash_offset: 0.0,
        }
    }

    #[test]
    fn fill_rect_has_exact_area() {
        let builder = PathBuilder::new();
        builder.add_rect(0.0, 0.0, 10.0, 20.0).unwrap();
        let path = builder.build().unwrap();
        let mesh = path
            .fill(FillOptions {
                tolerance: 0.1,
                fill_rule: FillRule::NonZero,
            })
            .unwrap();
        assert_eq!(mesh.vertices.len(), 4);
        assert_eq!(mesh.triangles.len(), 2);
        assert!((mesh_area(&mesh) - 200.0).abs() < 1e-3);
    }

    #[test]
    fn fill_into_reports_needed_size_then_succeeds() {
        let path = Path::from_svg("M 0 0 L 10 0 L 10 10 L 0 10 Z").unwrap();
        let opts = FillOptions {
            tolerance: 0.1,
            fill_rule: FillRule::NonZero,
        };
        let err = path.fill_into(opts, &mut [], &mut []).unwrap_err();
        let LyonError::BufferTooSmall {
            need_vertices,
            need_triangles,
        } = err
        else {
            panic!("expected BufferTooSmall, got {err:?}");
        };
        let mut vertices = vec![Vertex { x: 0.0, y: 0.0 }; need_vertices];
        let mut triangles = vec![
            Triangle {
                i0: 0,
                i1: 0,
                i2: 0
            };
            need_triangles
        ];
        let counts = path.fill_into(opts, &mut vertices, &mut triangles).unwrap();
        assert_eq!(counts.vertices, need_vertices);
        assert_eq!(counts.triangles, need_triangles);
    }

    #[test]
    fn svg_arc_and_stroke_succeed() {
        let mesh = stroke_svg(
            "M 10 80 Q 52.5 10, 95 80 T 180 80",
            StrokeOptions {
                line_width: 4.0,
                tolerance: 0.1,
                line_cap: LineCap::Round,
                line_join: LineJoin::Round,
                miter_limit: 4.0,
                dash: Vec::new(),
                dash_offset: 0.0,
            },
        )
        .unwrap();
        assert!(!mesh.vertices.is_empty());
        assert!(!mesh.triangles.is_empty());
    }

    #[test]
    fn stroke_with_normals_provides_outward_normals() {
        let path = Path::from_svg("M 0 0 L 20 0").unwrap();
        let opts = default_stroke_opts();
        let mesh = path.stroke_with_normals(opts.clone()).unwrap();
        assert_eq!(mesh.vertices.len(), 4);
        assert_eq!(mesh.triangles.len(), 2);
        for v in &mesh.vertices {
            let len = (v.nx * v.nx + v.ny * v.ny).sqrt();
            assert!((len - 1.0).abs() < 1e-4, "expected unit normal, got {v:?}");
            assert!(v.nx.abs() < 1e-4);
            assert!((v.ny.abs() - 1.0).abs() < 1e-4);
        }

        let err = path
            .stroke_with_normals_into(opts.clone(), &mut [], &mut [])
            .unwrap_err();
        let LyonError::BufferTooSmall {
            need_vertices,
            need_triangles,
        } = err
        else {
            panic!("expected BufferTooSmall, got {err:?}");
        };
        let mut verts = vec![
            NormalVertex {
                x: 0.0,
                y: 0.0,
                nx: 0.0,
                ny: 0.0
            };
            need_vertices
        ];
        let mut tris = vec![
            Triangle {
                i0: 0,
                i1: 0,
                i2: 0
            };
            need_triangles
        ];
        let counts = path
            .stroke_with_normals_into(opts, &mut verts, &mut tris)
            .unwrap();
        assert_eq!(counts.vertices, mesh.vertices.len());
        assert_eq!(counts.triangles, mesh.triangles.len());
    }

    #[test]
    fn transform_and_bounding_box() {
        let empty = PathBuilder::new().build().unwrap();
        let empty_box = empty.bounding_box();
        assert_eq!(empty_box.min_x, 0.0);
        assert_eq!(empty_box.min_y, 0.0);
        assert_eq!(empty_box.max_x, 0.0);
        assert_eq!(empty_box.max_y, 0.0);

        let builder = PathBuilder::new();
        builder.add_rect(2.0, 4.0, 10.0, 20.0).unwrap();
        let path = builder.build().unwrap();
        let bbox = path.bounding_box();
        assert!((bbox.min_x - 2.0).abs() < 1e-5);
        assert!((bbox.min_y - 4.0).abs() < 1e-5);
        assert!((bbox.max_x - 12.0).abs() < 1e-5);
        assert!((bbox.max_y - 24.0).abs() < 1e-5);

        let transformed = path.transformed(Transform {
            m11: 2.0,
            m12: 0.0,
            m21: 0.0,
            m22: 3.0,
            m31: 10.0,
            m32: -5.0,
        });
        let tbox = transformed.bounding_box();
        assert!((tbox.min_x - 14.0).abs() < 1e-5);
        assert!((tbox.min_y - 7.0).abs() < 1e-5);
        assert!((tbox.max_x - 34.0).abs() < 1e-5);
        assert!((tbox.max_y - 67.0).abs() < 1e-5);
    }

    #[test]
    fn dashed_stroke_splits_segments() {
        let path = Path::from_svg("M 0 0 L 100 0").unwrap();
        let solid = path.stroke(default_stroke_opts()).unwrap();
        let mut dashed_opts = default_stroke_opts();
        dashed_opts.dash = vec![10.0, 10.0];
        let dashed = path.stroke(dashed_opts).unwrap();
        assert_eq!(solid.triangles.len(), 2);
        assert_eq!(dashed.triangles.len(), 10);

        let mut odd_opts = default_stroke_opts();
        odd_opts.dash = vec![10.0];
        odd_opts.dash_offset = 5.0;
        let odd_dashed = path.stroke(odd_opts).unwrap();
        assert!(odd_dashed.triangles.len() > solid.triangles.len());
    }
}
