use crate::helpers::*;
use crate::ids::TUI_AND_LA_MOON_AND_OCEAN;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Tui and La, Moon and Ocean: Whenever Tui and La become tapped, draw a card.
// Whenever Tui and La become untapped, put a +1/+1 counter on them.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TUI_AND_LA_MOON_AND_OCEAN,
        "Tui and La, Moon and Ocean",
        "{3}{U}",
        &["Fish", "Spirit"],
        3,
        3,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::becomes_tapped(ObjectFilter::attached_self()),
            vec![],
            Effect::draw(1),
        )
        .with_text("Whenever Tui and La become tapped, draw a card."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::becomes_untapped(ObjectFilter::attached_self()),
            vec![],
            plus_one_counter_on(Objects::This),
        )
        .with_text("Whenever Tui and La become untapped, put a +1/+1 counter on them."),
    )
}
