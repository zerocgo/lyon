package lyon

// IdentityTransform returns the 2D identity affine transform.
func IdentityTransform() Transform {
	return Transform{
		M11: 1,
		M22: 1,
	}
}

// DefaultFillOptions returns the standard fill tessellation options
// (0.1 tolerance, non-zero winding rule).
func DefaultFillOptions() FillOptions {
	return FillOptions{
		Tolerance: 0.1,
		FillRule:  FillRuleNonZero,
	}
}

// DefaultStrokeOptions returns the standard stroke tessellation options
// (1.0 line width, 0.1 tolerance, butt cap, miter join, miter limit 4.0).
func DefaultStrokeOptions() StrokeOptions {
	return StrokeOptions{
		LineWidth:  1.0,
		Tolerance:  0.1,
		LineCap:    LineCapButt,
		LineJoin:   LineJoinMiter,
		MiterLimit: 4.0,
	}
}
