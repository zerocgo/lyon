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
	libPath := os.Getenv("SCARF_TEST_LIB")
	if libPath == "" {
		t.Skip("SCARF_TEST_LIB not set")
	}
	if err := lyon.Init(scarf.WithPath(libPath)); err != nil {
		t.Fatalf("lyon.Init: %v", err)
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

	opts := lyon.FillOptions{Tolerance: 0.05, FillRule: lyon.FillRuleNonZero{}}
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
	strokeOpts.LineJoin = lyon.LineJoinRound{}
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
		LineCap:    lyon.LineCapRound{},
		LineJoin:   lyon.LineJoinRound{},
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
