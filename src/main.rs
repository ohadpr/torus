mod renderer;
mod shapes;

#[cfg(test)]
mod tests;

use std::io::{Stdout, Write, stdout};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use crossterm::event::{Event, KeyCode, KeyEventKind, KeyModifiers};
use crossterm::{cursor, event, execute, queue, terminal};

use renderer::Canvas;
use shapes::Shape;

const SHAPE_NAMES: &[&str] = &[
    "torus",
    "cube",
    "filled-cube",
    "sierpinski",
    "icosahedron",
    "mobius",
    "lorenz",
];

const HELP: &str = "\
torus — ASCII 3D effects for empty tmux panes

Usage:
  torus [--shape NAME] [--fps N]
  torus --help

Shapes: torus, cube, filled-cube, sierpinski, icosahedron, mobius, lorenz

Any key cycles to the next shape. q or Esc quits.
";

struct Args {
    shape: Option<usize>,
    fps: u32,
}

fn parse_args() -> Result<Args, String> {
    let mut shape = None;
    let mut fps = 15u32;
    let mut it = std::env::args().skip(1);
    while let Some(a) = it.next() {
        match a.as_str() {
            "-h" | "--help" => {
                print!("{}", HELP);
                std::process::exit(0);
            }
            "--shape" => {
                let v = it.next().ok_or("--shape needs a value")?;
                let idx = SHAPE_NAMES
                    .iter()
                    .position(|n| *n == v.as_str())
                    .ok_or_else(|| format!("unknown shape: {v}"))?;
                shape = Some(idx);
            }
            "--fps" => {
                let v = it.next().ok_or("--fps needs a value")?;
                fps = v.parse().map_err(|_| format!("bad fps: {v}"))?;
                if fps == 0 || fps > 120 {
                    return Err("fps must be 1..=120".into());
                }
            }
            other => return Err(format!("unknown arg: {other}")),
        }
    }
    Ok(Args { shape, fps })
}

fn main() {
    let args = match parse_args() {
        Ok(a) => a,
        Err(e) => {
            eprintln!("torus: {e}");
            eprintln!("{}", HELP);
            std::process::exit(2);
        }
    };

    let mut shapes: Vec<Box<dyn Shape>> = vec![
        Box::new(shapes::torus::Torus),
        Box::new(shapes::cube::Cube),
        Box::new(shapes::filled_cube::FilledCube),
        Box::new(shapes::sierpinski::Sierpinski::new(4)),
        Box::new(shapes::icosahedron::Icosahedron::new()),
        Box::new(shapes::mobius::Mobius),
        Box::new(shapes::lorenz::Lorenz::new()),
    ];

    let mut idx = args.shape.unwrap_or_else(|| {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.subsec_nanos() as usize)
            .unwrap_or(0);
        nanos % shapes.len()
    });

    let mut out = stdout();
    if let Err(e) = enter(&mut out) {
        eprintln!("torus: failed to enter alternate screen: {e}");
        std::process::exit(1);
    }
    let result = run_loop(&mut out, &mut shapes, &mut idx, args.fps);
    let _ = leave(&mut out);
    if let Err(e) = result {
        eprintln!("torus: {e}");
        std::process::exit(1);
    }
}

fn enter(out: &mut Stdout) -> std::io::Result<()> {
    terminal::enable_raw_mode()?;
    execute!(
        out,
        terminal::EnterAlternateScreen,
        terminal::DisableLineWrap,
        cursor::Hide,
    )?;
    Ok(())
}

fn leave(out: &mut Stdout) -> std::io::Result<()> {
    execute!(
        out,
        cursor::Show,
        terminal::EnableLineWrap,
        terminal::LeaveAlternateScreen,
    )?;
    terminal::disable_raw_mode()?;
    Ok(())
}

fn run_loop(
    out: &mut Stdout,
    shapes: &mut [Box<dyn Shape>],
    idx: &mut usize,
    fps: u32,
) -> std::io::Result<()> {
    let frame_dur = Duration::from_secs_f64(1.0 / fps as f64);
    let start = Instant::now();
    let mut next_frame = Instant::now();
    let mut canvas = Canvas::new(80, 24);
    let mut last_size = (0u16, 0u16);

    loop {
        // Drain pending input. Multiple keys in one tick still cycle once.
        let mut cycled = false;
        while event::poll(Duration::from_millis(0))? {
            match event::read()? {
                Event::Key(k)
                    if k.kind == KeyEventKind::Press || k.kind == KeyEventKind::Repeat =>
                {
                    match k.code {
                        KeyCode::Char('q') | KeyCode::Char('Q') | KeyCode::Esc => return Ok(()),
                        KeyCode::Char('c' | 'd') if k.modifiers.contains(KeyModifiers::CONTROL) => {
                            return Ok(());
                        }
                        _ => cycled = true,
                    }
                }
                Event::Resize(_, _) => {} // handled below via terminal::size
                _ => {}
            }
        }
        if cycled {
            *idx = (*idx + 1) % shapes.len();
        }

        let size = terminal::size().unwrap_or((80, 24));
        if size != last_size {
            let (w, h) = (size.0.max(8) as usize, size.1.max(4) as usize);
            canvas = Canvas::new(w, h);
            queue!(out, terminal::Clear(terminal::ClearType::All))?;
            last_size = size;
        }

        canvas.clear();
        let t = start.elapsed().as_secs_f32();
        shapes[*idx].render(&mut canvas, t);

        queue!(out, cursor::MoveTo(0, 0))?;
        canvas.write_to(out)?;
        out.flush()?;

        next_frame += frame_dur;
        let now = Instant::now();
        if next_frame > now {
            std::thread::sleep(next_frame - now);
        } else {
            // We fell behind; resync rather than burning catch-up frames.
            next_frame = now;
        }
    }
}
