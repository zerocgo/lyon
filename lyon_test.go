package lyon_test

import (
	"errors"
	"math"
	"os"
	"testing"

	scarf "github.com/ekesti/scarf/runtime"
	"github.com/zerocgo/lyon"
)

func initTestLib(t *testing.T) {
	t.Helper()
	if libPath := os.Getenv("SCARF_TEST_LIB"); libPath != "" {
		if err := lyon.Init(scarf.WithPath(libPath)); err != nil {
			t.Fatalf("lyon.Init: %v", err)
		}
		return
	}
	if err := lyon.Init(); err != nil {
		if os.Getenv("SCARF_REQUIRE_EMBEDDED") != "" {
			t.Fatalf("lyon.Init (embedded): %v", err)
		}
		t.Skipf("SCARF_TEST_LIB not set and embedded library unavailable: %v", err)
	}
}

func meshArea(vertices []lyon.Vertex, triangles []lyon.Triangle) float64 {
	var total float64
	for _, tri := range triangles {
		a := vertices[tri.I0]
		b := vertices[tri.I1]
		c := vertices[tri.I2]
		cross := float64(b.X-a.X)*float64(c.Y-a.Y) - float64(c.X-a.X)*float64(b.Y-a.Y)
		total += 0.5 * math.Abs(cross)
	}
	return total
}

func TestPathBuilderAndFill(t *testing.T) {
	initTestLib(t)

	builder := lyon.NewPathBuilder()
	defer builder.Close()

	if err := builder.AddRect(0, 0, 10, 20); err != nil {
		t.Fatalf("AddRect: %v", err)
	}
	path, err := builder.Build()
	if err != nil {
		t.Fatalf("Build: %v", err)
	}
	defer path.Close()

	// Reusing a consumed builder must return a typed error.
	if err := builder.AddRect(0, 0, 1, 1); !errors.Is(err, lyon.LyonErrorBuilderConsumed{}) {
		t.Fatalf("expected BuilderConsumed, got %T %v", err, err)
	}

	mesh, err := path.Fill(lyon.DefaultFillOptions())
	if err != nil {
		t.Fatalf("Fill: %v", err)
	}
	if len(mesh.Vertices) != 4 || len(mesh.Triangles) != 2 {
		t.Fatalf("unexpected rect mesh counts: %d vertices, %d triangles", len(mesh.Vertices), len(mesh.Triangles))
	}
	if area := meshArea(mesh.Vertices, mesh.Triangles); math.Abs(area-200) > 1e-3 {
		t.Fatalf("unexpected rect area: %v", area)
	}
}

func TestFillIntoAndStrokeInto(t *testing.T) {
	initTestLib(t)

	builder := lyon.NewPathBuilder()
	defer builder.Close()

	if err := builder.AddCircle(lyon.Point{X: 0, Y: 0}, 10); err != nil {
		t.Fatalf("AddCircle: %v", err)
	}
	path, err := builder.Build()
	if err != nil {
		t.Fatalf("Build: %v", err)
	}
	defer path.Close()

	opts := lyon.FillOptions{Tolerance: 0.05, FillRule: lyon.FillRuleNonZero}
	_, err = path.FillInto(opts, nil, nil)
	var tooSmall lyon.LyonErrorBufferTooSmall
	if !errors.As(err, &tooSmall) {
		t.Fatalf("expected LyonErrorBufferTooSmall, got %T %v", err, err)
	}

	verts := make([]lyon.Vertex, tooSmall.NeedVertices)
	tris := make([]lyon.Triangle, tooSmall.NeedTriangles)
	counts, err := path.FillInto(opts, verts, tris)
	if err != nil {
		t.Fatalf("FillInto: %v", err)
	}
	if counts.Vertices != tooSmall.NeedVertices || counts.Triangles != tooSmall.NeedTriangles {
		t.Fatalf("counts mismatch: got %+v, want %+v", counts, tooSmall)
	}
	expectedArea := math.Pi * 100
	if area := meshArea(verts[:counts.Vertices], tris[:counts.Triangles]); math.Abs(area-expectedArea) > 2.0 {
		t.Fatalf("unexpected circle area: got %v, want ~%v", area, expectedArea)
	}

	strokeOpts := lyon.DefaultStrokeOptions()
	strokeOpts.LineWidth = 2.0
	strokeOpts.LineJoin = lyon.LineJoinRound
	_, err = path.StrokeInto(strokeOpts, nil, nil)
	if !errors.As(err, &tooSmall) {
		t.Fatalf("expected LyonErrorBufferTooSmall for StrokeInto, got %T %v", err, err)
	}
	sVerts := make([]lyon.Vertex, tooSmall.NeedVertices)
	sTris := make([]lyon.Triangle, tooSmall.NeedTriangles)
	sCounts, err := path.StrokeInto(strokeOpts, sVerts, sTris)
	if err != nil {
		t.Fatalf("StrokeInto: %v", err)
	}
	if sCounts.Vertices == 0 || sCounts.Triangles == 0 {
		t.Fatalf("expected non-empty stroke mesh, got %+v", sCounts)
	}
}

func TestStrokeWithNormalsInto(t *testing.T) {
	initTestLib(t)

	path, err := lyon.PathFromSvg("M 0 0 L 24 0 L 24 12")
	if err != nil {
		t.Fatalf("PathFromSvg: %v", err)
	}
	defer path.Close()

	opts := lyon.DefaultStrokeOptions()
	opts.LineWidth = 4.0
	opts.LineJoin = lyon.LineJoinMiter

	mesh, err := path.StrokeWithNormals(opts)
	if err != nil {
		t.Fatalf("StrokeWithNormals: %v", err)
	}
	if len(mesh.Vertices) == 0 || len(mesh.Triangles) == 0 {
		t.Fatalf("expected non-empty normal mesh, got %d verts, %d tris", len(mesh.Vertices), len(mesh.Triangles))
	}

	_, err = path.StrokeWithNormalsInto(opts, nil, nil)
	var tooSmall lyon.LyonErrorBufferTooSmall
	if !errors.As(err, &tooSmall) {
		t.Fatalf("expected LyonErrorBufferTooSmall, got %T %v", err, err)
	}

	verts := make([]lyon.NormalVertex, tooSmall.NeedVertices)
	tris := make([]lyon.Triangle, tooSmall.NeedTriangles)
	counts, err := path.StrokeWithNormalsInto(opts, verts, tris)
	if err != nil {
		t.Fatalf("StrokeWithNormalsInto: %v", err)
	}
	if counts.Vertices != uint(len(mesh.Vertices)) || counts.Triangles != uint(len(mesh.Triangles)) {
		t.Fatalf("counts mismatch: got %+v, want verts=%d tris=%d", counts, len(mesh.Vertices), len(mesh.Triangles))
	}
	for i, v := range verts[:counts.Vertices] {
		nLen := math.Hypot(float64(v.Nx), float64(v.Ny))
		if math.IsNaN(nLen) || math.IsInf(nLen, 0) || nLen < 0.5 {
			t.Fatalf("vertex %d has invalid outward normal: %+v (len=%v)", i, v, nLen)
		}
	}
}

func TestTransformAndBoundingBox(t *testing.T) {
	initTestLib(t)

	emptyBuilder := lyon.NewPathBuilder()
	emptyPath, err := emptyBuilder.Build()
	emptyBuilder.Close()
	if err != nil {
		t.Fatalf("Build empty: %v", err)
	}
	defer emptyPath.Close()
	if bb := emptyPath.BoundingBox(); bb != (lyon.Rect{}) {
		t.Fatalf("expected zero bbox for empty path, got %+v", bb)
	}

	builder := lyon.NewPathBuilder()
	if err := builder.AddRect(5, 10, 20, 30); err != nil {
		t.Fatalf("AddRect: %v", err)
	}
	path, err := builder.Build()
	builder.Close()
	if err != nil {
		t.Fatalf("Build: %v", err)
	}
	defer path.Close()

	bb := path.BoundingBox()
	if math.Abs(float64(bb.MinX-5)) > 1e-4 || math.Abs(float64(bb.MinY-10)) > 1e-4 ||
		math.Abs(float64(bb.MaxX-25)) > 1e-4 || math.Abs(float64(bb.MaxY-40)) > 1e-4 {
		t.Fatalf("unexpected bbox: %+v", bb)
	}

	id := path.Transformed(lyon.IdentityTransform())
	defer id.Close()
	if idBB := id.BoundingBox(); idBB != bb {
		t.Fatalf("identity transform changed bbox: got %+v, want %+v", idBB, bb)
	}

	scaled := path.Transformed(lyon.Transform{
		M11: 2,
		M22: 3,
		M31: 10,
		M32: -5,
	})
	defer scaled.Close()

	sbb := scaled.BoundingBox()
	if math.Abs(float64(sbb.MinX-20)) > 1e-4 || math.Abs(float64(sbb.MinY-25)) > 1e-4 ||
		math.Abs(float64(sbb.MaxX-60)) > 1e-4 || math.Abs(float64(sbb.MaxY-115)) > 1e-4 {
		t.Fatalf("unexpected transformed bbox: %+v", sbb)
	}

	mesh, err := scaled.Fill(lyon.DefaultFillOptions())
	if err != nil {
		t.Fatalf("Fill transformed: %v", err)
	}
	if area := meshArea(mesh.Vertices, mesh.Triangles); math.Abs(area-3600) > 1e-2 {
		t.Fatalf("unexpected transformed area: got %v, want 3600", area)
	}
}

func TestDashedStroke(t *testing.T) {
	initTestLib(t)

	path, err := lyon.PathFromSvg("M 0 0 L 100 0 L 100 100 Z")
	if err != nil {
		t.Fatalf("PathFromSvg: %v", err)
	}
	defer path.Close()

	solidOpts := lyon.DefaultStrokeOptions()
	solidOpts.LineWidth = 2.0
	solid, err := path.Stroke(solidOpts)
	if err != nil {
		t.Fatalf("Stroke solid: %v", err)
	}

	dashedOpts := solidOpts
	dashedOpts.Dash = []float32{6, 4}
	dashedOpts.DashOffset = 2
	dashed, err := path.Stroke(dashedOpts)
	if err != nil {
		t.Fatalf("Stroke dashed: %v", err)
	}

	if len(dashed.Triangles) <= len(solid.Triangles) {
		t.Fatalf("expected dashed stroke to produce more triangles than solid: dashed=%d solid=%d",
			len(dashed.Triangles), len(solid.Triangles))
	}
	if len(dashed.Vertices) <= len(solid.Vertices) {
		t.Fatalf("expected dashed stroke to produce more vertices than solid: dashed=%d solid=%d",
			len(dashed.Vertices), len(solid.Vertices))
	}

	// Verify dashed strokes work with StrokeWithNormalsInto as well.
	_, err = path.StrokeWithNormalsInto(dashedOpts, nil, nil)
	var tooSmall lyon.LyonErrorBufferTooSmall
	if !errors.As(err, &tooSmall) {
		t.Fatalf("expected LyonErrorBufferTooSmall, got %T %v", err, err)
	}
	nVerts := make([]lyon.NormalVertex, tooSmall.NeedVertices)
	nTris := make([]lyon.Triangle, tooSmall.NeedTriangles)
	counts, err := path.StrokeWithNormalsInto(dashedOpts, nVerts, nTris)
	if err != nil {
		t.Fatalf("StrokeWithNormalsInto dashed: %v", err)
	}
	if counts.Triangles != uint(len(dashed.Triangles)) {
		t.Fatalf("dashed normal stroke triangle count mismatch: got %d, want %d", counts.Triangles, len(dashed.Triangles))
	}
}

func TestSVGPathAndErrors(t *testing.T) {
	initTestLib(t)

	mesh, err := lyon.FillSvg("M 0 0 H 12 V 8 H 0 Z", lyon.DefaultFillOptions())
	if err != nil {
		t.Fatalf("FillSvg: %v", err)
	}
	if area := meshArea(mesh.Vertices, mesh.Triangles); math.Abs(area-96) > 1e-3 {
		t.Fatalf("unexpected SVG rect area: %v", area)
	}

	strokeMesh, err := lyon.StrokeSvg("M 10 80 Q 52.5 10 95 80 T 180 80", lyon.StrokeOptions{
		LineWidth:  3.0,
		Tolerance:  0.1,
		LineCap:    lyon.LineCapRound,
		LineJoin:   lyon.LineJoinRound,
		MiterLimit: 4.0,
	})
	if err != nil {
		t.Fatalf("StrokeSvg: %v", err)
	}
	if len(strokeMesh.Vertices) == 0 || len(strokeMesh.Triangles) == 0 {
		t.Fatal("expected non-empty stroke mesh")
	}

	_, err = lyon.PathFromSvg("not a path")
	var invalid lyon.LyonErrorInvalidPath
	if !errors.As(err, &invalid) {
		t.Fatalf("expected LyonErrorInvalidPath, got %T %v", err, err)
	}
}
