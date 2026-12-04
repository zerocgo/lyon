### lyon

[![CI](https://github.com/zerocgo/lyon/actions/workflows/ci.yml/badge.svg)](https://github.com/zerocgo/lyon/actions/workflows/ci.yml)
[![Go Reference](https://pkg.go.dev/badge/github.com/zerocgo/lyon.svg)](https://pkg.go.dev/github.com/zerocgo/lyon)

Zero-`cgo` Go bindings for [`lyon`](https://github.com/nical/lyon) powered by [`scarf`](https://github.com/ekesti/scarf).

Tessellates 2D vector paths and SVG path strings into GPU-ready vertex and triangle buffers with `CGO_ENABLED=0` across 64-bit `linux`, `darwin`, and `windows` (`amd64` and `arm64`).

#### Features

- **Fill & Stroke Tessellation** — `Path.Fill`, `Path.Stroke`, `FillSvg`, and `StrokeSvg` with configurable winding rule (`FillRuleNonZero`, `FillRuleEvenOdd`), line caps (`LineCapButt`, `LineCapSquare`, `LineCapRound`), and joins (`LineJoinMiter`, `LineJoinMiterClip`, `LineJoinRound`, `LineJoinBevel`).
- **Zero-Allocation Frame Loops** — `Path.FillInto`, `Path.StrokeInto`, and `Path.StrokeWithNormalsInto` write directly into caller-owned slices, returning `LyonErrorBufferTooSmall` with exact required counts on overflow.
- **Anti-Aliasing Normals** — `Path.StrokeWithNormals` and `Path.StrokeWithNormalsInto` emit `NormalVertex{X, Y, Nx, Ny}` carrying mitered outward unit normals for GPU shader feathering.
- **Dashed Strokes** — Set `Dash` and `DashOffset` on `StrokeOptions` for SVG/Canvas2D-compatible dashed stroking.
- **2D Transforms & Tight Bounding Boxes** — `Path.Transformed(Transform)` and `Path.BoundingBox() Rect`.

#### Usage

```sh
go get github.com/zerocgo/lyon
```

```go
builder := lyon.NewPathBuilder()
defer builder.Close()

_ = builder.AddRoundedRect(0, 0, 120, 48, 8, 8, 8, 8)
path, err := builder.Build()
if err != nil {
	log.Fatal(err)
}
defer path.Close()

// Transform and query tight AABB.
moved := path.Transformed(lyon.Transform{M11: 1, M22: 1, M31: 16, M32: 16})
defer moved.Close()
bounds := moved.BoundingBox()
_ = bounds

// Dashed stroke with outward normals for GPU anti-aliasing.
opts := lyon.DefaultStrokeOptions()
opts.LineWidth = 2.0
opts.LineCap = lyon.LineCapRound
opts.Dash = []float32{8, 4}

mesh, err := moved.StrokeWithNormals(opts)
if err != nil {
	log.Fatal(err)
}
// Upload mesh.Vertices ([]lyon.NormalVertex) and mesh.Triangles ([]lyon.Triangle) to your GPU.
```

#### Benchmarks

Measured on Linux `amd64` (Ryzen 7 PRO 8840HS, Go 1.27.3 `CGO_ENABLED=0`, release `cdylib` with `lto = "thin"`):

| Workload | Native Rust | `zerocgo/lyon` | Pure Go (`tdewolff/canvas`) | Speedup vs Go |
| --- | ---: | ---: | ---: | ---: |
| Rounded rect `FillInto` | `1.95 µs` | `2.06 µs` (`0 B`) | — | — |
| 32-bezier star `FillInto` (vs `Flatten`) | `77.7 µs` | `73.1 µs` (`0 B`) | `153.8 µs` (`412 KB`) | **2.1×** |
| 32-bezier star `StrokeInto` | `49.9 µs` | `48.4 µs` (`0 B`) | `1.61 ms` (`2.02 MB`) | **33.3×** |

### License

[MIT](LICENSE). Made by [Ray](https://github.com/so1ve) & [Ekesti Labs](https://github.com/ekesti) with ♥️
