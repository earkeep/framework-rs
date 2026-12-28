//! Charts with bar, line, area and point marks, as in Swift Charts.

use earkeep_framework::{
    prelude::*,
    scene::{Rect, Shape},
    style::Str,
    tree::{Draw, Painter},
};

use crate::theme::token;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Mark {
    #[default]
    Bar,
    Line,
    Area,
    Point,
}

#[derive(Props)]
pub struct ChartProps {
    /// What the chart is about.
    pub label: Str,
    /// The name along the bottom and the value of each.
    pub data: Vec<(String, f64)>,
    #[prop(default)]
    pub mark: Mark,
    /// After each value, such as "GB".
    #[prop(default = "".into())]
    pub unit: Str,
    #[prop(default = Style::NONE)]
    pub style: Style,
}

/// The top of the value axis: a round number at or above the largest.
fn ceiling(data: &[(String, f64)]) -> f64 {
    let max = data.iter().map(|d| d.1).fold(0.0, f64::max);
    if max <= 0.0 {
        return 1.0;
    }
    let step = 10f64.powf(max.log10().floor());
    let lead = max / step;
    let nice = [1.0, 2.0, 2.5, 4.0, 5.0, 8.0, 10.0].into_iter().find(|n| *n >= lead - 1e-9).unwrap_or(10.0);
    nice * step
}

fn number(value: f64) -> String {
    if value.fract() == 0.0 { format!("{value}") } else { format!("{value:.1}") }
}

fn draw(p: &mut Painter, data: &[f64], top: f64, mark: Mark) {
    let (w, h) = p.size();
    let (grid, color) = (p.color(&token::border), p.foreground());
    for i in 0..=2 {
        let y = (h - 1.0) * i as f32 / 2.0;
        p.rect(Rect::new(0.0, y, w, 1.0), grid, 0.0);
    }
    let count = data.len().max(1) as f32;
    let slot = w / count;
    let at = |i: usize| (slot * (i as f32 + 0.5), h - (data[i] / top) as f32 * (h - 2.0) - 1.0);
    if mark == Mark::Bar {
        for i in 0..data.len() {
            let (x, y) = at(i);
            let wide = (slot * 0.62).min(36.0);
            p.rect(Rect::new(x - wide / 2.0, y, wide, h - y), color, 4.0_f32.min((h - y) / 2.0));
        }
        return;
    }
    // An icon is a square, so the path is drawn in one as large as the longer side.
    let side = w.max(h);
    let square = |p: &mut Painter, path: String, stroke: Option<f32>, color| {
        p.draw(Shape::Icon { path: path.into(), rect: Rect::new(0.0, 0.0, side, side), view_box: side, stroke, color });
    };
    if matches!(mark, Mark::Line | Mark::Area) && data.len() > 1 {
        let line: Vec<String> = (0..data.len()).map(|i| format!("{} {}", at(i).0, at(i).1)).collect();
        let line = line.join("L");
        if mark == Mark::Area {
            let closed = format!("M{} {h}L{line}L{} {h}Z", at(0).0, at(data.len() - 1).0);
            square(p, closed, None, color.fade(0.18));
        }
        square(p, format!("M{line}"), Some(2.0), color);
    }
    for i in 0..data.len() {
        let (x, y) = at(i);
        if mark != Mark::Area {
            p.rect(Rect::new(x - 3.5, y - 3.5, 7.0, 7.0), color, 3.5);
        }
    }
}

/// A chart with a value axis, grid lines and a name under each value. Screen readers get each
/// value by its name.
#[derive(Default)]
pub struct Chart;

fn name_under(text: String) -> Template {
    template! { <text decorative style={X_TEXT}>{text.clone()}</text> }
}

#[view]
impl View for Chart {
    type Props = ChartProps;
    fn render(&self, props: Props<ChartProps>) -> Template {
        let top = {
            let props = props.clone();
            move || ceiling(&props.data())
        };
        let (middle, highest) = (top.clone(), top.clone());
        let plot = {
            let (props, top) = (props.clone(), top.clone());
            move || {
                let data: Vec<f64> = props.data().iter().map(|d| d.1).collect();
                let (top, mark) = (top(), props.mark());
                Draw::new(move |p| draw(p, &data, top, mark))
            }
        };
        let names = {
            let props = props.clone();
            move || props.data().into_iter().map(|d| d.0).enumerate().collect::<Vec<_>>()
        };
        let values = {
            let props = props.clone();
            move || props.data().into_iter().enumerate().collect::<Vec<_>>()
        };
        let spoken = {
            let props = props.clone();
            move |(_, (name, value)): (usize, (String, f64))| {
                let label = format!("{name}: {} {}", number(value), props.unit());
                template! { <box role="listitem" label={label.clone()} style={SPOKEN} /> }
            }
        };
        template! {
            <box style={[CHART, props.style()]}>
                <box style={AXIS}>
                    <text decorative style={Y_TEXT}>{number(highest())}</text>
                    <text decorative style={Y_TEXT}>{number(middle() / 2.0)}</text>
                    <text decorative style={Y_TEXT}>"0"</text>
                </box>
                <box style={PLOT_AND_NAMES}>
                    <canvas style={PLOT} draw={plot()} />
                    <box style={NAMES}>
                        {repeat(names(), |n| n.clone(), |(_, name)| name_under(name))}
                    </box>
                </box>
                <box role="list" label={props.label()} style={SPOKEN_LIST}>
                    {repeat(values(), |v| (v.0, v.1.0.clone(), v.1.1.to_bits()), spoken.clone())}
                </box>
            </box>
        }
    }
}
const CHART: Style = css! { display: flex; gap: 6px; height: 140px; min-width: 0; position: relative; };
const AXIS: Style = css! { display: flex; flex-direction: column; justify-content: space-between; align-items: flex-end; padding-bottom: 12px; };
const Y_TEXT: Style = css! { font-family: $sans; font-size: 10px; color: $text-2; };
const PLOT_AND_NAMES: Style =
    css! { display: flex; flex-direction: column; flex: 1; min-width: 0; gap: 4px; padding-top: 6px; };
const PLOT: Style = css! { flex: 1; min-height: 0; color: $accent; };
const NAMES: Style = css! { display: grid; grid-auto-flow: column; grid-auto-columns: minmax(0, 1fr); };
const X_TEXT: Style =
    css! { font-family: $sans; font-size: 10px; color: $text-2; text-align: center; white-space: nowrap; };
const SPOKEN_LIST: Style = css! { position: absolute; width: 1px; height: 1px; overflow: hidden; };
const SPOKEN: Style = css! { width: 1px; height: 1px; };

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_axis_ends_at_a_round_number() {
        let of = |v: f64| ceiling(&[(String::new(), v)]);
        assert_eq!(of(0.0), 1.0);
        assert_eq!(of(7.0), 8.0);
        assert_eq!(of(23.0), 25.0);
        assert_eq!(of(100.0), 100.0);
        assert_eq!(of(101.0), 200.0);
    }
}
