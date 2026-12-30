use anyhow::{Context, Result};
use plotters::prelude::*;
use std::{fs, path::Path};

fn cents(n: i32) -> f64 {
    1200.0 * (1.0 + 1.0 / f64::from(n)).log2()
}

fn main() -> Result<()> {
    let mut opt = resvg::usvg::Options::default();
    opt.fontdb_mut().load_system_fonts();
    let font = ["Helvetica", "Arial", "Liberation Sans", "DejaVu Sans"]
        .into_iter()
        .find(|name| {
            opt.fontdb
                .faces()
                .any(|face| face.families.iter().any(|(family, _)| family == name))
        })
        .context("install Helvetica, Arial, Liberation Sans or DejaVu Sans for the chart labels")?;
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("examples/engraving/src/figures");
    fs::create_dir_all(&dir)?;
    let path = dir.join("partials.svg");
    let canvas = SVGBackend::new(&path, (960, 480)).into_drawing_area();
    canvas.fill(&WHITE)?;
    let ink = RGBColor(34, 46, 69);
    let teal = RGBColor(0, 103, 111);
    let rust = RGBColor(164, 66, 24);
    let light = RGBColor(211, 219, 224);
    let label = (font, 21).into_font().color(&ink);
    canvas.draw(&Text::new(
        "Interval to the next partial (cents)",
        (50, 20),
        &label,
    ))?;
    let mut chart = ChartBuilder::on(&canvas)
        .margin_top(75)
        .margin_left(28)
        .margin_right(58)
        .margin_bottom(38)
        .x_label_area_size(54)
        .y_label_area_size(58)
        .build_cartesian_2d(12..32, 40f64..150f64)?;
    chart
        .configure_mesh()
        .disable_x_mesh()
        .light_line_style(WHITE)
        .bold_line_style(light)
        .axis_style(ink)
        .label_style((font, 19).into_font().color(&ink))
        .y_labels(6)
        .x_labels(11)
        .y_label_formatter(&|v| format!("{v:.0}"))
        .draw()?;
    chart.draw_series(DashedLineSeries::new(
        [(12, 100.), (32, 100.)],
        9,
        6,
        rust.stroke_width(2),
    ))?;
    chart.draw_series(LineSeries::new(
        (12..=32).map(|n| (n, cents(n))),
        teal.stroke_width(3),
    ))?;
    chart.draw_series((12..=32).map(|n| Circle::new((n, cents(n)), 5, teal.filled())))?;
    chart.draw_series(std::iter::once(Text::new(
        "One equal-tempered semitone",
        (23, 111.),
        (font, 19).into_font().color(&rust),
    )))?;
    let point = chart.backend_coord(&(17, cents(17)));
    canvas.draw(&Circle::new(point, 9, ink.stroke_width(2)))?;
    canvas.draw(&PathElement::new(
        vec![(point.0 + 7, point.1 - 8), (point.0 + 61, point.1 - 61)],
        ink.stroke_width(1),
    ))?;
    canvas.draw(&Text::new("17 to 18", (point.0 + 66, point.1 - 89), &label))?;
    canvas.draw(&Text::new(
        format!("{:.2} cents", cents(17)),
        (point.0 + 66, point.1 - 54),
        &label,
    ))?;
    canvas.draw(&Text::new("Lower partial number", (370, 438), &label))?;
    canvas.present()?;
    drop(chart);
    drop(canvas);
    let tree = resvg::usvg::Tree::from_data(&fs::read(&path)?, &opt)?;
    let mut png = resvg::tiny_skia::Pixmap::new(1920, 960).context("allocating the chart image")?;
    resvg::render(
        &tree,
        resvg::tiny_skia::Transform::from_scale(2., 2.),
        &mut png.as_mut(),
    );
    png.save_png(dir.join("partials.png"))?;
    Ok(())
}
