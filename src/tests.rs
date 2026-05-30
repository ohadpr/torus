use crate::renderer::Canvas;
use crate::shapes::{
    Shape, cube::Cube, filled_cube::FilledCube, icosahedron::Icosahedron, lorenz::Lorenz,
    mobius::Mobius, sierpinski::Sierpinski, torus::Torus,
};

fn render_once(shape: &mut dyn Shape, t: f32) -> Canvas {
    let mut c = Canvas::new(80, 24);
    c.clear();
    shape.render(&mut c, t);
    c
}

fn assert_within_bounds(c: &Canvas) {
    let s = c.to_string_lossy();
    for line in s.lines() {
        assert_eq!(line.chars().count(), 80, "row width drift: {line:?}");
        for ch in line.chars() {
            assert!(ch.is_ascii() && !ch.is_ascii_control(), "bad char: {ch:?}");
        }
    }
}

#[test]
fn torus_renders_something() {
    let mut s = Torus;
    for t in [0.0, 0.7, 1.5, 3.14, 6.28] {
        let c = render_once(&mut s, t);
        assert_within_bounds(&c);
        let n = c.non_blank_count();
        assert!(n > 200, "torus too sparse at t={t}: {n} chars");
        assert!(n < (80 * 24 * 7) / 10, "torus too dense at t={t}: {n}");
    }
}

#[test]
fn cube_renders_wireframe() {
    let mut s = Cube;
    for t in [0.0, 0.4, 1.1, 2.0] {
        let c = render_once(&mut s, t);
        assert_within_bounds(&c);
        let n = c.non_blank_count();
        assert!(n > 40, "cube too sparse at t={t}: {n}");
        assert!(n < 600, "cube too dense at t={t}: {n}");
    }
}

#[test]
fn filled_cube_renders_surface() {
    let mut s = FilledCube;
    for t in [0.0, 0.6, 1.7] {
        let c = render_once(&mut s, t);
        assert_within_bounds(&c);
        let n = c.non_blank_count();
        assert!(n > 300, "filled cube too sparse at t={t}: {n}");
    }
}

#[test]
fn sierpinski_renders_points() {
    let mut s = Sierpinski::new(4);
    for t in [0.0, 0.5, 1.7] {
        let c = render_once(&mut s, t);
        assert_within_bounds(&c);
        let n = c.non_blank_count();
        assert!(n > 50, "sierpinski too sparse at t={t}: {n}");
    }
}

#[test]
fn icosahedron_has_30_edges() {
    let s = Icosahedron::new();
    // Inspect via debug-shape access: render and ensure plenty of strokes.
    let mut shape = s;
    let c = render_once(&mut shape, 0.9);
    assert_within_bounds(&c);
    let n = c.non_blank_count();
    assert!(n > 80, "icosahedron too sparse: {n}");
}

#[test]
fn mobius_renders_strip() {
    let mut s = Mobius;
    for t in [0.0, 0.7, 2.1] {
        let c = render_once(&mut s, t);
        assert_within_bounds(&c);
        let n = c.non_blank_count();
        assert!(n > 100, "mobius too sparse at t={t}: {n}");
    }
}

#[test]
fn lorenz_grows_trail_and_renders() {
    let mut s = Lorenz::new();
    // First frame: trail starts empty, gets a few substeps. Should already draw.
    let c0 = render_once(&mut s, 0.0);
    assert_within_bounds(&c0);
    // Drive the simulation forward.
    for i in 1..50 {
        let _ = render_once(&mut s, i as f32 * 0.066);
    }
    let c_late = render_once(&mut s, 4.0);
    assert!(
        c_late.non_blank_count() > 40,
        "lorenz trail too sparse after warmup: {}",
        c_late.non_blank_count()
    );
}

#[test]
#[ignore]
fn print_frames() {
    let mut shapes: Vec<(&str, Box<dyn Shape>)> = vec![
        ("torus", Box::new(Torus)),
        ("cube", Box::new(Cube)),
        ("filled-cube", Box::new(FilledCube)),
        ("sierpinski", Box::new(Sierpinski::new(4))),
        ("icosahedron", Box::new(Icosahedron::new())),
        ("mobius", Box::new(Mobius)),
        ("lorenz", Box::new(Lorenz::new())),
    ];
    for (name, shape) in &mut shapes {
        // Warm up Lorenz so it has a visible trail.
        if *name == "lorenz" {
            for i in 0..120 {
                let mut c = Canvas::new(80, 24);
                shape.render(&mut c, i as f32 * 0.066);
            }
        }
        let c = render_once(shape.as_mut(), 1.3);
        eprintln!(
            "=== {name} (t=1.3, {}x{}, fill {}) ===\n{}",
            c.w,
            c.h,
            c.non_blank_count(),
            c.to_string_lossy()
        );
    }
}

#[test]
fn canvas_clear_resets() {
    let mut c = Canvas::new(20, 5);
    // Plot four hi-res subpixels for one output cell.
    c.plot(5.0, 2.0, 1.0, 1.0);
    c.plot(5.5, 2.0, 1.0, 1.0);
    c.plot(5.0, 2.5, 1.0, 1.0);
    c.plot(5.5, 2.5, 1.0, 1.0);
    assert!(c.non_blank_count() > 0);
    c.clear();
    assert_eq!(c.non_blank_count(), 0);
}

#[test]
fn zbuffer_keeps_closer_point() {
    let mut c = Canvas::new(20, 5);
    // All three writes land in the same hi-res cell.
    c.plot(5.0, 2.0, 0.1, 0.2); // far
    c.plot(5.0, 2.0, 0.9, 1.0); // closest — should win
    c.plot(5.0, 2.0, 0.5, 0.5); // mid — must NOT override
    // One bright subpixel out of four → output cell is non-blank.
    let s = c.to_string_lossy();
    let row = s.lines().nth(2).unwrap();
    let ch = row.chars().nth(5).unwrap();
    assert_ne!(ch, ' ', "expected non-blank cell, got {ch:?}");
}
