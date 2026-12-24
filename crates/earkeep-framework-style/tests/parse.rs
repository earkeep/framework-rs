use earkeep_framework_style::*;

fn decls(css: &str) -> Vec<Decl> {
    Style::parse(css).unwrap_or_else(|e| panic!("{css}: {e} at {}", e.at)).decls.to_vec()
}
fn error(css: &str) -> (String, String) {
    let e = Style::parse(css).expect_err(css);
    (e.message, css[e.at..].split([' ', ';', '(']).next().unwrap().to_string())
}
fn sheet(css: &str) -> Sheet {
    let mut s = Sheet::INITIAL;
    s.apply(&decls(css), &|_| false, &Surroundings::default());
    s
}

#[test]
fn shorthands_expand_as_in_css() {
    let s = sheet("padding: 1px 2px 3px; margin: 0 auto; flex: 1; gap: 4px 8px; inset: 0");
    assert_eq!(
        (s.padding_top, s.padding_right, s.padding_bottom, s.padding_left),
        (Length::Px(1.), Length::Px(2.), Length::Px(3.), Length::Px(2.))
    );
    assert_eq!((s.margin_top, s.margin_left), (Length::ZERO, Length::Auto));
    assert_eq!((s.flex_grow, s.flex_shrink, s.flex_basis), (1., 1., Length::Percent(0.)));
    assert_eq!((s.row_gap, s.column_gap, s.left), (Length::Px(4.), Length::Px(8.), Length::ZERO));
}

#[test]
fn borders_take_their_parts_in_any_order() {
    assert_eq!(decls("border-top: solid 2px $border"), decls("border-top: 2px solid $border"));
    assert_eq!(sheet("border: none").border_top_width, Length::ZERO);
}

#[test]
fn grids() {
    let s = sheet(
        r#"grid-template-columns: 132px minmax(0, 1fr) repeat(auto-fill, 20px 1fr); grid-template-areas: "side head" "side main"; grid-area: side; grid-row: 2 / span 3"#,
    );
    assert_eq!(s.grid_template_columns.len(), 3);
    assert_eq!(s.grid_template_areas.len(), 2);
    assert_eq!(
        (s.grid_column_start, s.grid_column_end),
        (GridLine::Area("side".into()), GridLine::Area("side".into()))
    );
    assert_eq!((s.grid_row_start, s.grid_row_end), (GridLine::Line(2), GridLine::Span(3)));
}

#[test]
fn colours() {
    let color = |css: &str| match &decls(&format!("color: {css}"))[..] {
        [Decl::Color(Paint::Fixed(c))] => *c,
        other => panic!("{other:?}"),
    };
    for css in ["#fff", "\"#ffffff\"", "white", "rgb(255, 255, 255)", "rgb(100% 100% 100%)"] {
        assert_eq!(color(css), Color::WHITE, "{css}");
    }
    assert_eq!(color("rgba(0, 0, 0, 0.5)").a, 128);
    assert_eq!(color("#0b102080"), Color::hex(0x0b102080));
}

#[test]
fn st4_states_apply_in_order() {
    let d = decls("color: #000; &:hover { color: #fff; }");
    let mut s = Sheet::INITIAL;
    s.apply(&d, &|s| s == State::Hover, &Surroundings::default());
    assert_eq!(s.color, Paint::Fixed(Color::WHITE));
}

#[test]
fn conditions() {
    let d = decls(
        "width: 1px; @container (width < 480px) { width: 2px } @media (prefers-color-scheme: dark) and (width >= 600px) { height: 3px }",
    );
    let at = |container: f32, window: f32| {
        let mut s = Sheet::INITIAL;
        s.apply(
            &d,
            &|_| false,
            &Surroundings {
                container: (container, 0.),
                window: (window, 0.),
                dark: true,
                reduced_motion: false,
                ..Default::default()
            },
        );
        (s.width, s.height)
    };
    assert_eq!(at(480., 600.), (Length::Px(1.), Length::Px(3.)));
    assert_eq!(at(479., 599.), (Length::Px(2.), Length::Auto));
}

#[test]
fn st6_mistakes_say_what_and_where() {
    let (message, word) = error("display: flex; paddin: 1px");
    assert!(message.contains("Did you mean `padding`?"), "{message}");
    assert_eq!(word, "paddin:");
    assert_eq!(error("padding: 12").0, "`12` needs a unit, as in `12px`");
    assert_eq!(error("color: $nope").0, "there is no token `$nope`");
    assert_eq!(error("color: $radius").0, "`$radius` is not a colour");
    assert_eq!(error("width: $accent").0, "`$accent` is not a length");
    assert_eq!(error("display: inline").1, "inline");
    assert!(error("p { color: #fff }").0.contains("Only states of the element itself"));
    for bad in [
        "width: 1px 2px",
        "color:",
        "transition: opacity",
        "width: 5parsecs",
        "&:first-child { width: 1px }",
        "border: 1px dashed #fff",
    ] {
        error(bad);
    }
}

#[test]
fn values_written_as_code_name_their_types() {
    let mut code = String::new();
    Items::<Decl>::from(decls("color: $text-2; &:hover { width: 50%; }")).code(&mut code);
    assert_eq!(
        code,
        "Items::Fixed({ const L: &[Decl] = &[Decl::Color(Paint::Token(token::text_2,)),Decl::When(State::Hover,Items::Fixed({ const L: &[Decl] = &[Decl::Width(Length::Percent(0.5f32,)),]; L })),]; L })"
    );
}

#[test]
fn easing_starts_and_ends_where_it_should() {
    for t in [Timing::EASE, Timing::LINEAR, Timing::Bezier(0.42, 0., 0.58, 1.)] {
        assert!(t.at(0.) < 0.001 && t.at(1.) > 0.999);
    }
    assert!((Timing::LINEAR.at(0.3) - 0.3).abs() < 0.001 && Timing::EASE.at(0.3) > 0.4);
}

#[test]
fn backdrop_filter_glass_and_their_questions() {
    let found = decls("backdrop-filter: blur(20px) saturate(180%) brightness(1.1); glass: refraction(12px) rim(50%)");
    assert_eq!(
        found,
        [
            Decl::BackdropFilter(
                vec![Filter::Blur(Length::Px(20.0)), Filter::Saturate(1.8), Filter::Brightness(1.1)].into()
            ),
            Decl::Glass(Glass { refraction: Length::Px(12.0), rim: 0.5 }),
        ]
    );
    assert_eq!(
        decls("backdrop-filter: none; glass: none"),
        [Decl::BackdropFilter(vec![].into()), Decl::Glass(Glass::NONE),]
    );
    assert_eq!(decls("glass: rim(1)"), [Decl::Glass(Glass { refraction: Length::ZERO, rim: 1.0 })]);
    for bad in [
        "backdrop-filter: blur(-1px)",
        "backdrop-filter: blur(10%)",
        "backdrop-filter: blur(2)",
        "backdrop-filter: saturate(-1)",
        "backdrop-filter: contrast(2)",
        "glass: 12px",
        "glass:",
    ] {
        error(bad);
    }

    let mut sheet = Sheet::INITIAL;
    let style = decls(
        "@media (prefers-reduced-transparency: reduce) { backdrop-filter: none }; &:indeterminate { opacity: 0.5 }",
    );
    let surroundings = Surroundings { reduced_transparency: true, ..Default::default() };
    sheet.backdrop_filter = vec![Filter::Saturate(2.0)].into();
    sheet.apply(&style, &|state| state == State::Indeterminate, &surroundings);
    assert_eq!((sheet.backdrop_filter.len(), sheet.opacity), (0, 0.5));
}

#[test]
fn animations() {
    let found = decls("animation: spin 1s linear infinite, fade 200ms 50ms ease-out 2 alternate both paused");
    let Decl::Animation(all) = &found[0] else { panic!("{found:?}") };
    let spin = Animation {
        name: "spin".into(),
        seconds: 1.0,
        timing: Timing::LINEAR,
        count: Count::Infinite,
        ..Animation::NONE
    };
    let fade = Animation {
        name: "fade".into(),
        seconds: 0.2,
        delay: 0.05,
        timing: Timing::EASE_OUT,
        count: Count::Times(2.0),
        direction: Direction::Alternate,
        fill: Fill::Both,
        state: PlayState::Paused,
    };
    assert_eq!(all[..], [spin, fade]);
    assert!(error("animation: 1s linear").0.contains("needs the name"));
    assert!(error("animation: spin").0.contains("needs a duration"));
    assert!(error("animation: spin 1s wobble").0.contains("unexpected `wobble`"));
}

#[test]
fn keyframes_are_sorted_and_checked() {
    let found = decls(
        "@keyframes a { to { opacity: 1 } 20%, 60% { animation-timing-function: linear; margin: 1px 2px } from { opacity: 0 } }",
    );
    let Decl::Keyframes(name, frames) = &found[0] else { panic!("{found:?}") };
    assert_eq!((&**name, frames.iter().map(|f| f.at).collect::<Vec<_>>()), ("a", vec![0.0, 0.2, 0.6, 1.0]));
    assert_eq!((frames[1].timing.clone(), frames[1].decls.len()), (Some(Timing::LINEAR), 4));
    assert!(error("@keyframes a { to { display: none } }").0.contains("bit by bit"));
    error("@keyframes a { middle { opacity: 0 } }");
    error("@keyframes a { 120% { opacity: 0 } }");
    error("&:hover { @keyframes a { to { opacity: 0 } } }");
}

#[test]
fn parts_of_transitions_and_animations() {
    let sheet = |css: &str| {
        let mut s = Sheet::INITIAL;
        s.apply(&decls(css), &|_| false, &Surroundings::default());
        s
    };
    let s =
        sheet("transition: opacity 100ms, transform 200ms; transition-delay: 10ms; transition-duration: 1s, 2s, 3s");
    let seen: Vec<_> = s.transition.iter().map(|t| (t.what, t.seconds, t.delay)).collect();
    assert_eq!(seen, [(Channel::Opacity, 1.0, 0.01), (Channel::Transform, 2.0, 0.01)]);
    let s = sheet("transition-duration: 1s; transition-property: width, margin");
    assert_eq!(
        s.transition.iter().map(|t| (t.what, t.seconds)).collect::<Vec<_>>(),
        [(Channel::Width, 1.0), (Channel::Margin, 1.0)]
    );
    let s = sheet(
        "animation-delay: 5ms; animation-name: a, b; animation-duration: 1s; animation-iteration-count: infinite, 3",
    );
    let seen: Vec<_> = s.animation.iter().map(|a| (a.name.to_string(), a.seconds, a.delay, a.count.clone())).collect();
    assert_eq!(seen, [("a".into(), 1.0, 0.005, Count::Infinite), ("b".into(), 1.0, 0.005, Count::Times(3.0))]);
    assert!(sheet("transition: opacity 1s; transition-property: none").transition.is_empty());
}

#[test]
fn every_timing_function() {
    let at = |css: &str, t: f32| {
        let found = decls(&format!("transition-timing-function: {css}"));
        let Decl::TransitionPart(TransitionPart::Timings(all)) = &found[0] else { panic!("{found:?}") };
        (all[0].at(t) * 1000.0).round() / 1000.0
    };
    assert_eq!([at("steps(4)", 0.3), at("steps(4, start)", 0.3), at("steps(3, jump-none)", 0.4)], [0.25, 0.5, 0.5]);
    assert_eq!([at("steps(3, jump-both)", 0.4), at("step-end", 0.9), at("step-start", 0.0)], [0.5, 0.0, 1.0]);
    assert_eq!(
        [at("linear(0, 0.5, 1)", 0.25), at("linear(0, 1.2 50%, 1)", 0.5), at("linear(0, 1.2 50%, 1)", 1.0)],
        [0.25, 1.2, 1.0]
    );
    assert!(error("transition: opacity 1s cubic-bezier(2, 0, 0, 1)").0.contains("go from 0 to 1"));
    error("transition: opacity 1s linear(1)");
}

#[test]
fn transform_origin() {
    let at = |css: &str| match &decls(&format!("transform-origin: {css}"))[0] {
        Decl::TransformOrigin(o) => (o.x.clone(), o.y.clone()),
        other => panic!("{other:?}"),
    };
    let part = Length::Percent;
    assert_eq!(at("top"), (part(0.5), part(0.0)));
    assert_eq!(at("bottom right"), (part(1.0), part(1.0)));
    assert_eq!(at("10px 20%"), (Length::Px(10.0), part(0.2)));
}
