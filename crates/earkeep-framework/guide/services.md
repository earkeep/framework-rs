# ViewModels and services

A small view needs neither. When there is logic worth a test, put it in a ViewModel: a trait that says what the view can read and do, and a type that does it.

```
use earkeep_framework::prelude::*;

/// Shared by all who ask for it.
pub struct Cart {
    pub items: List<String>,
}
#[service]
impl Cart {
    pub fn new() -> Self {
        Self { items: List::default() }
    }
}

#[view_model]
pub trait CartViewModel {
    fn count(&self) -> usize;
    fn clear(&self);
}
pub struct CartVm {
    cart: Rc<Cart>,
}
#[service]
impl CartVm {
    pub fn new(cart: Rc<Cart>) -> Self {
        Self { cart }
    }
}
impl CartViewModel for CartVm {
    fn count(&self) -> usize {
        self.cart.items.len()
    }
    fn clear(&self) {
        self.cart.items.clear();
    }
}

container! {
    pub Shop { provides: [Cart, CartVm => dyn CartViewModel] }
}

#[derive(Default)]
pub struct CartView;
#[component(container = Shop)]
impl View for CartView {
    type Vm = dyn CartViewModel;
    fn render(self: Rc<Self>, vm: Rc<Self::Vm>) -> Template {
        view! {
            <text>{vm.count()} " in the cart"</text>
            <button on:click={vm.clear}>"Empty it"</button>
        }
    }
}
# fn main() {}
```

- `#[service]` lets a container make the type. Its arguments are what it needs.
- `container!` lists what there is. If something in it asks for a service that is not there, the program does not compile, and the message names both.
- What only the outside can give, such as files or the network, goes in `needs: […]` and comes from `App::new(…)`. Tests give a fake one.
- `#[view_model]` also writes a stub for stories and tests: `CartStub` for `CartViewModel`.

`examples/todos` is a whole app made this way: storage behind a trait, saving with a delay, errors, dialogs.
