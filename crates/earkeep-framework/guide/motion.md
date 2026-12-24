# Motion

There are four ways to move something. Take the first that does it.

| what | how |
| --- | --- |
| A style changes: hovering, opening, choosing | `transition` |
| Something appears or goes away | `@starting` and `@leaving` |
| It goes through steps, or on and on | `animation` with `@keyframes` |
| Code decides where it goes: dragging, springs, sequences | `Animated`, `ElementRef::play` |

## Transitions

```
use earkeep_framework::prelude::*;

const CARD: Style = css! {
    transform: scale(1); transition: transform 180ms ease-out, background 120ms;
    &:hover { transform: scale(1.02); background: $accent-soft; }
};
```

Each property goes its own way: one that starts does not disturb the others, and one that turns round goes back in the time it took. `transition-property`, `-duration`, `-delay` and `-timing-function` change one part of what an earlier style said.

The timing functions are those of CSS: `ease`, `linear`, `ease-in`, `ease-out`, `ease-in-out`, `cubic-bezier()`, `steps()` and `linear(0, 1.1 60%, 1)`, which can draw a spring.

What is only painted is cheap: colours, `opacity`, `transform`, `border-radius`, `box-shadow`, `outline`, `backdrop-filter`. Sizes, margins, paddings, gaps, `top` and its siblings, `flex` and fonts can move too, but the page is laid out for each frame. Where `transform` does it, take that.

`width` and `height` also go to and from `auto`, which CSS does only when asked:

```
use earkeep_framework::prelude::*;

const BODY: Style = css! { overflow: hidden; transition: height 200ms ease; };
const CLOSED: Style = css! { height: 0; };
```

Two values with nothing between them, such as `16px` and `50%` for a margin, change at once. So do gradients, halfway.

## Appearing and going away

`@starting` is what an element that has just appeared changes from. `@leaving` is what it changes to when it is taken away:

```
use earkeep_framework::prelude::*;

const POPOVER: Style = css! {
    transform-origin: top; transition: opacity 120ms ease-out, transform 120ms ease-out;
    @starting { opacity: 0; transform: scale(0.96); }
    @leaving { opacity: 0; transition-duration: 80ms; }
};
```

Nothing else is needed: `{if open.get() { .. }}` takes it off the page, and it stays in sight until its transitions and animations are over. For everything else it is gone at once: the pointer goes through it, the focus is back, tests and screen readers do not find it.

- It keeps its place in the layout until then. `@leaving { height: 0; }` lets what is below move up; `@leaving { position: absolute; }` gives the place away at once.
- Only what is itself taken away leaves in this way: a row in a page that is closed goes with the page.
- A `<layer>` leaves even when it is taken away with something around it. In it the outermost elements with a `@leaving` count as well, so the scrim fades while the panel slides.

## Keyframes

```
use earkeep_framework::prelude::*;

const SPINNER: Style = css! {
    animation: spin 900ms linear infinite;
    @keyframes spin { to { transform: rotate(1turn); } }
};
```

As there is no cascade, `@keyframes` belong to the element: they are in the same style as the `animation`, or in another one that the element has. A keyframe takes what a transition can change. A missing `from` or `to` is what the styles say.

`animation` takes everything it does in CSS, for several animations at once: a delay, a number or `infinite`, `reverse`, `alternate` and `alternate-reverse`, `forwards`, `backwards` and `both`, `paused`. The parts have their own properties, so items can follow each other:

```ignore
<box style={[ROW, css! { animation-delay: {i * 40}ms; }]} />
```

`on:animationend` and `on:transitionend` say when one is over.

## Values that move

An [`Animated`](crate::view::Animated) is a value that goes to another one bit by bit. What reads it follows.

```
use earkeep_framework::prelude::*;

#[derive(Default)]
struct Sidebar { open: Value<bool> }
#[component]
impl View for Sidebar {
    type Props = ();
    fn render(&self, _: Props<()>) -> Template {
        let open = self.open.clone();
        let width = Animated::follow({
            let open = open.clone();
            move || if open.get() { 280.0 } else { 48.0 }
        })
        .by(Spring::SNAPPY);
        view! {
            <box style={css! { width: {width.get()}px; }}>
                <button on:click={|_| open.toggle()}>"Menu"</button>
            </box>
        }
    }
}
# fn main() {}
```

- `Animated::new(0.0)` is moved by hand: `x.to(100.0)`, `x.to_by(0.0, Motion::ms(120))`, `x.set(0.0)` at once, `x.stop()`.
- It moves by a [`Spring`](crate::view::Spring), which keeps its speed when it is sent elsewhere, or by [`Motion::ms(200).ease(Timing::EASE_OUT)`](crate::view::Motion). `.after(..)` waits first.
- It can hold an `f32`, a pair of them, a `Point`, a `Rect` or a `Color`.
- It can be awaited, so a sequence reads as one:

```
use earkeep_framework::prelude::*;

async fn hint(x: Animated<f32>) {
    x.to_by(24.0, Motion::ms(200)).await;
    x.to_by(0.0, Spring::BOUNCY).await;
}
```

The wait gives true when it arrived, and false when it was sent elsewhere or stopped.

## Playing an animation from code

`ElementRef::play` runs the animation of a style once, on top of what the element does by itself:

```
use earkeep_framework::prelude::*;

const SHAKE: Style = css! {
    animation: shake 320ms ease-in-out;
    @keyframes shake {
        20%, 60% { transform: translate(-6px, 0); }
        40%, 80% { transform: translate(6px, 0); }
    }
};

async fn refuse(field: ElementRef) {
    field.play(&SHAKE).await;
    field.focus();
}
```

What it gives back can `pause()`, `resume()`, `seek(..)`, `finish()` and `stop()`. Dropping it changes nothing.

## Drawing

In a `<canvas>`, `p.animate()` gives the seconds that have passed and asks for another frame. For what no element can show.

## Less motion

Some people ask their system for less motion. Transitions and animations with an end are then over at once, nothing lingers when it leaves, and an `Animated` arrives immediately. What goes on and on still does, since a spinner means something; `@media (prefers-reduced-motion: reduce) { animation: none; }` stops it.

## Tests

Time stands still in a test until `ui.advance(Duration::from_millis(100))`, which shows the page as it is at that moment. What leaves is gone for `by_role` and `has_text` at once.
