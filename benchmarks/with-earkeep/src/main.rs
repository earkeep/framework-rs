use common::{COLUMNS, Data, SCALE, SIZE, Scene, Subject};
use earkeep_framework::{
    container::Store,
    prelude::*,
    reactive,
    render::{Gpu, Offscreen},
    scene::Point,
    tree::Tree,
    view::{Root, component},
};

type Labels = Vec<Value<String>>;

#[derive(Props)]
struct GridProps {
    labels: Rc<Labels>,
}
#[derive(Default)]
struct Grid;
#[view]
impl View for Grid {
    type Props = GridProps;
    fn render(self: Rc<Self>, props: Props<GridProps>) -> Template {
        template! {
            <box style={GRID}>
                {repeat((0..common::LINES).collect::<Vec<_>>(), |i| *i, move |i| line(i, props.labels()))}
            </box>
        }
    }
}
fn line(line: usize, labels: Rc<Labels>) -> Template {
    let cells: Vec<usize> = (line * COLUMNS..(line + 1) * COLUMNS).collect();
    template! { <box style={GRID_LINE}>{repeat(cells.clone(), |i| *i, move |i| cell(i, labels[i].clone()))}</box> }
}
fn cell(i: usize, label: Value<String>) -> Template {
    template! { <box style={[CELL, background(common::cell_color(i))]}><text style={CELL_TEXT}>{label.get()}</text></box> }
}

#[derive(Clone, PartialEq)]
struct RowData {
    i: usize,
    name: String,
    subject: String,
    figure: String,
}
#[derive(Props)]
struct ListProps {
    rows: Rc<Vec<RowData>>,
}
#[derive(Default)]
struct Rows;
#[view]
impl View for Rows {
    type Props = ListProps;
    fn render(self: Rc<Self>, props: Props<ListProps>) -> Template {
        template! { <box style={LIST}>{repeat(props.rows().to_vec(), |row| row.i, row)}</box> }
    }
}
fn row(row: RowData) -> Template {
    template! {
        <box style={ROW}>
            <box style={[MARK, background(common::mark_color(row.i))]} />
            <text style={NAME}>{row.name.clone()}</text>
            <text style={SUBJECT}>{row.subject.clone()}</text>
            <text style={FIGURE}>{row.figure.clone()}</text>
        </box>
    }
}

const GRID: Style = css! {
    display: flex; flex-direction: column; gap: 6px; padding: 6px; background: #ffffff; width: 100%; height: 100%;
};
const GRID_LINE: Style = css! { display: flex; gap: 6px; height: 33px; };
const CELL: Style = css! {
    display: flex; flex: 1; min-width: 0; align-items: center; justify-content: center;
    border: 1px solid #d5d9e0; border-radius: 6px;
};
const CELL_TEXT: Style = css! { font-family: "Arial"; font-size: 12px; color: #1f2430; };
const LIST: Style = css! {
    display: flex; flex-direction: column; overflow-y: auto; background: #ffffff; width: 100%; height: 100%;
};
const ROW: Style = css! {
    display: flex; align-items: center; gap: 12px; padding: 0 12px; height: 36px; flex-shrink: 0;
    border-bottom: 1px solid #d5d9e0;
};
const MARK: Style = css! { width: 20px; height: 20px; border-radius: 10px; flex-shrink: 0; };
const NAME: Style = css! { font-family: "Arial"; font-size: 14px; color: #1f2430; width: 200px; flex-shrink: 0; };
const SUBJECT: Style = css! { font-family: "Arial"; font-size: 14px; color: #6b7280; flex: 1; min-width: 0; };
const FIGURE: Style = css! {
    font-family: "Arial"; font-size: 14px; color: #6b7280; width: 80px; flex-shrink: 0; text-align: right;
};

fn background(color: u32) -> Style {
    match color {
        0xe8f0fe => css! { background: #e8f0fe; },
        0xe6f4ea => css! { background: #e6f4ea; },
        0xfef7e0 => css! { background: #fef7e0; },
        0xfce8e6 => css! { background: #fce8e6; },
        0xf3e8fd => css! { background: #f3e8fd; },
        0x1a73e8 => css! { background: #1a73e8; },
        0x188038 => css! { background: #188038; },
        0xe37400 => css! { background: #e37400; },
        0xd93025 => css! { background: #d93025; },
        0x9334e6 => css! { background: #9334e6; },
        other => panic!("no style for {other:06x}"),
    }
}

struct Earkeep {
    gpu: Rc<Gpu>,
    target: Offscreen,
    tree: Tree,
    labels: Rc<Labels>,
    _root: Root,
}

fn pixels((width, height): (u32, u32)) -> (u32, u32) {
    (width * SCALE as u32, height * SCALE as u32)
}

impl Subject for Earkeep {
    const NAME: &'static str = "earkeep";
    type Gpu = Rc<Gpu>;
    fn open() -> Rc<Gpu> {
        Rc::new(Gpu::headless().expect("a GPU"))
    }
    fn new(gpu: &Rc<Gpu>, scene: Scene, data: &Data) -> Self {
        let tree = Tree::new((SIZE.0 as f32, SIZE.1 as f32), SCALE);
        let labels: Rc<Labels> = Rc::new(data.labels.iter().cloned().map(Value::new).collect());
        let template = match scene {
            Scene::Grid => component::<Grid>(GridProps { labels: labels.clone() }),
            Scene::List => component::<Rows>(ListProps {
                rows: Rc::new(
                    data.rows
                        .iter()
                        .enumerate()
                        .map(|(i, r)| RowData {
                            i,
                            name: r.name.clone(),
                            subject: r.subject.clone(),
                            figure: r.figure.clone(),
                        })
                        .collect(),
                ),
            }),
        };
        let root = Root::new(&tree, &Store::root("benchmark", |_| ()), template);
        Self { gpu: gpu.clone(), target: Offscreen::new(gpu, pixels(SIZE)), tree, labels, _root: root }
    }
    fn change(&mut self, changed: &[usize], data: &Data) {
        for i in changed {
            self.labels[*i].set(data.labels[*i].clone());
        }
    }
    fn scroll(&mut self, y: f32) {
        let list = self.tree.children(self.tree.root())[0];
        self.tree.scroll_to(list, Point::new(0.0, y));
    }
    fn resize(&mut self, size: (u32, u32)) {
        self.tree.resize((size.0 as f32, size.1 as f32), SCALE);
        self.target.resize(&self.gpu, pixels(size));
    }
    fn draw(&mut self, _: &Data) {
        reactive::flush();
        let frame = self.tree.frame();
        self.target.draw(&self.gpu, &frame.scene);
    }
    fn wait(&mut self) {
        self.target.wait(&self.gpu).expect("the GPU answers");
    }
    fn pixels(&mut self) -> (u32, u32, Vec<u8>) {
        let image = self.target.read(&self.gpu).expect("the GPU answers");
        (image.width(), image.height(), image.rgba().to_vec())
    }
}

fn main() {
    common::main::<Earkeep>(include_str!("../Cargo.lock"), "earkeep-framework");
}
