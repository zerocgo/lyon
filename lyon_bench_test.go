package lyon_test

import (
	"math"
	"testing"

	"github.com/zerocgo/lyon"
)

func buildBenchStarPath(b *testing.B, points int) *lyon.Path {
	b.Helper()
	builder := lyon.NewPathBuilder()
	defer builder.Close()

	const (
		outerR = 100.0
		innerR = 45.0
	)
	total := points * 2
	pt := func(i int) lyon.Point {
		angle := float64(i) * math.Pi / float64(points)
		r := outerR
		if i%2 == 1 {
			r = innerR
		}
		return lyon.Point{
			X: float32(r * math.Cos(angle)),
			Y: float32(r * math.Sin(angle)),
		}
	}
	if err := builder.Begin(pt(0)); err != nil {
		b.Fatalf("Begin: %v", err)
	}
	for i := 0; i < total; i += 2 {
		ctrl := pt(i + 1)
		next := pt((i + 2) % total)
		if err := builder.QuadraticBezierTo(ctrl, next); err != nil {
			b.Fatalf("QuadraticBezierTo: %v", err)
		}
	}
	if err := builder.End(true); err != nil {
		b.Fatalf("End: %v", err)
	}
	path, err := builder.Build()
	if err != nil {
		b.Fatalf("Build: %v", err)
	}
	return path
}

func BenchmarkRoundedRectFillInto(b *testing.B) {
	initTestLib(b)
	builder := lyon.NewPathBuilder()
	defer builder.Close()
	if err := builder.AddRoundedRect(0, 0, 200, 120, 16, 16, 16, 16); err != nil {
		b.Fatalf("AddRoundedRect: %v", err)
	}
	path, err := builder.Build()
	if err != nil {
		b.Fatalf("Build: %v", err)
	}
	defer path.Close()

	opts := lyon.DefaultFillOptions()
	verts := make([]lyon.Vertex, 1024)
	tris := make([]lyon.Triangle, 1024)
	b.ResetTimer()
	for b.Loop() {
		if _, err := path.FillInto(opts, verts, tris); err != nil {
			b.Fatalf("FillInto: %v", err)
		}
	}
}

func BenchmarkStar32FillInto(b *testing.B) {
	initTestLib(b)
	path := buildBenchStarPath(b, 32)
	defer path.Close()

	opts := lyon.DefaultFillOptions()
	verts := make([]lyon.Vertex, 4096)
	tris := make([]lyon.Triangle, 4096)
	b.ResetTimer()
	for b.Loop() {
		if _, err := path.FillInto(opts, verts, tris); err != nil {
			b.Fatalf("FillInto: %v", err)
		}
	}
}

func BenchmarkStar32StrokeInto(b *testing.B) {
	initTestLib(b)
	path := buildBenchStarPath(b, 32)
	defer path.Close()

	opts := lyon.DefaultStrokeOptions()
	opts.LineWidth = 3.0
	verts := make([]lyon.Vertex, 8192)
	tris := make([]lyon.Triangle, 8192)
	b.ResetTimer()
	for b.Loop() {
		if _, err := path.StrokeInto(opts, verts, tris); err != nil {
			b.Fatalf("StrokeInto: %v", err)
		}
	}
}
