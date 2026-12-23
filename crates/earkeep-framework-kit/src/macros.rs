/// Makes the components of a kit from a module of looks.
///
/// The module has a constant for each: `BUTTON`, `ICON_BUTTON`, `SWITCH`, `CHECKBOX`, `RADIO`,
/// `SEGMENTED`, `TABS`, `NAVIGATION`, `SLIDER`, `TEXT_FIELD`, `SELECT`, `POPUP`, `PROGRESS`,
/// `SPINNER`, `CARD`, `ROWS`, `ROW`, `DIALOG`, `BADGE`, `BANNER`, `TOOLTIP`, `NUMBER_FIELD`, `TIME_FIELD`,
/// `TIME_PICKER`, `COMBO_BOX`, `TOKEN_FIELD`, `MENU_BAR`, `MENU` and `CALENDAR`.
#[macro_export]
macro_rules! components {
    ($looks:path) => {
        use $looks as __looks;
        $crate::component! {
            /// A button: `<Button kind={Kind::Primary} on:click={vm.save}>"Save"</Button>`.
            Button(ButtonProps) => button(BUTTON);
            /// A button with only an icon.
            IconButton(IconButtonProps) => icon_button(ICON_BUTTON);
            /// On or off, at once.
            Switch(ToggleProps) => switch(SWITCH);
            /// On or off, as part of a form. It shows its label.
            Checkbox(ToggleProps) => checkbox(CHECKBOX);
            /// One of a few, all of them on show.
            RadioGroup(ChoiceProps) => choice(RADIO, $crate::parts::ChoiceRole::Radio);
            /// One of a few, side by side.
            Segmented(ChoiceProps) => choice(SEGMENTED, $crate::parts::ChoiceRole::Radio);
            /// Which part of a page to show.
            Tabs(ChoiceProps) => choice(TABS, $crate::parts::ChoiceRole::Tab);
            /// The main places of the app.
            Navigation(NavigationProps) => navigation(NAVIGATION);
            /// A number in a range.
            Slider(SliderProps) => slider(SLIDER);
            /// A line of text, with its label.
            TextField(TextFieldProps) => text_field(TEXT_FIELD);
            /// One of many, in a list that opens.
            Select(ChoiceProps) => select(SELECT);
            /// A button that opens a menu.
            MenuButton(MenuButtonProps) => menu_button(BUTTON, &__looks::POPUP);
            /// How far something is, or that it is going on.
            Progress(ProgressProps) => progress(PROGRESS);
            /// Something is going on.
            Spinner(SpinnerProps) => spinner(SPINNER);
            /// A surface with something on it.
            Card(CardProps) => card(CARD);
            /// Rows that belong together.
            Rows(RowsProps) => rows(ROWS);
            /// A line of [`Rows`].
            Row(RowProps) => row(ROW);
            /// A question in front of everything else. It opens while `open` is true.
            Dialog(DialogProps) => dialog(DIALOG);
            /// A word about something.
            Badge(BadgeProps) => badge(BADGE);
            /// A message in the page.
            Banner(BannerProps) => banner(BANNER);
            /// Says more about what is in it.
            Tooltip(TooltipProps) => tooltip(TOOLTIP);
            /// A number with steps.
            NumberField(NumberProps) => number_field(NUMBER_FIELD);
            /// A time typed into its segments.
            TimeField(TimeProps) => time_field(TIME_FIELD);
            /// A time picked from columns.
            TimePicker(TimeProps) => time_picker(TIME_PICKER);
            /// Type, or take one of the options.
            ComboBox(SuggestProps) => suggest(COMBO_BOX);
            /// Several words in one field.
            TokenField(TokensProps) => token_field(TOKEN_FIELD);
            /// The menus of a window.
            MenuBar(MenuBarProps) => menu_bar(MENU_BAR);
            /// A menu at the pointer, for its children.
            ContextMenu(ContextMenuProps) => context_menu(MENU);
            /// A month of days.
            Calendar(CalendarProps) => calendar(CALENDAR);
        }
        #[doc(no_inline)]
        pub use $crate::{Kind, MenuItem, Place, Tone};
    };
}

#[doc(hidden)]
#[macro_export]
macro_rules! component {
    ($($(#[$doc:meta])* $name:ident($props:ident) => $part:ident($look:ident $(, $more:expr)?);)+) => { $(
        $(#[$doc])*
        #[derive(Default)]
        pub struct $name;
        #[::earkeep_framework::component]
        impl ::earkeep_framework::view::View for $name {
            type Props = $crate::$props;
            fn render(
                &self, props: ::earkeep_framework::container::Props<$crate::$props>,
            ) -> ::earkeep_framework::view::Template {
                $crate::parts::$part(props, &__looks::$look $(, $more)?)
            }
        }
    )+ };
}
