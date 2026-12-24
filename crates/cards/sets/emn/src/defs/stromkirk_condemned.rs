use crate::ids::STROMKIRK_CONDEMNED;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Stromkirk Condemned: Discard a card: Vampires you control get +1/+1 until end of turn. Activate only once each turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        STROMKIRK_CONDEMNED,
        "Stromkirk Condemned",
        "{B}{B}",
        &["Vampire", "Horror"],
        2,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::DiscardCard],
            vec![],
            Effect::Pump {
                what: Objects::Matching(ObjectFilter::permanent().subtype("Vampire").you_control()),
                power: 1.into(),
                toughness: 1.into(),
            },
        )
        .activate_only_once_each_turn()
        .with_text("Discard a card: Vampires you control get +1/+1 until end of turn. Activate only once each turn."),
    )
}
