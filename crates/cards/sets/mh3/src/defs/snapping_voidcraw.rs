use crate::helpers::*;
use crate::ids::SNAPPING_VOIDCRAW;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::mana::ManaType::Colorless;

// Snapping Voidcraw: Devoid (This card has no color.)
// {T}: Add {C}{C}.
// {3}{C}, {T}: Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SNAPPING_VOIDCRAW,
        "Snapping Voidcraw",
        "{1}{G}{U}",
        &["Eldrazi", "Turtle"],
        1,
        3,
    )
    .devoid()
    .with_ability(tap_mana_ability(Effect::produce(ManaProduce::Fixed(vec![
        Colorless, Colorless,
    ]))))
    .with_ability(
        Ability::activated(vec![mana("{3}{C}"), Cost::Tap], vec![], Effect::draw(1))
            .with_text("{3}{C}, {T}: Draw a card."),
    )
}
