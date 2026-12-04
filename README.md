### lyon

[![CI](https://github.com/zerocgo/lyon/actions/workflows/ci.yml/badge.svg)](https://github.com/zerocgo/lyon/actions/workflows/ci.yml)
[![Go Reference](https://pkg.go.dev/badge/github.com/zerocgo/lyon.svg)](https://pkg.go.dev/github.com/zerocgo/lyon)

Zero-`cgo` Go bindings for [`lyon`](https://github.com/nical/lyon) powered by [`scarf`](https://github.com/ekesti/scarf).

Tessellates 2D vector paths and SVG path strings into GPU-ready vertex and triangle buffers with `CGO_ENABLED=0` across 64-bit `linux`, `darwin`, and `windows` (`amd64` and `arm64`).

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

mesh, err := path.Fill(lyon.DefaultFillOptions())
if err != nil {
	log.Fatal(err)
}
// Upload mesh.Vertices ([]lyon.Vertex) and mesh.Triangles ([]lyon.Triangle) to your GPU.
```

For zero-allocation frame loops, call `path.FillInto(opts, vertices, triangles)` or `path.StrokeInto(opts, vertices, triangles)` to tessellate directly into caller-owned slices, or use `lyon.FillSvg` / `lyon.StrokeSvg` for SVG `d` strings.

### License

[MIT](LICENSE). Made by [Ray](https://github.com/so1ve) & [Ekesti Labs](https://github.com/ekesti) with ♥️
