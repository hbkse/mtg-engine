use crate::ids::THUNDERSCAPE_FAMILIAR;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Thunderscape Familiar: First strike
// Black spells and green spells you cast cost {1} less to cast.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        THUNDERSCAPE_FAMILIAR,
        "Thunderscape Familiar",
        "{1}{R}",
        &["Kavu"],
        1,
        1,
    )
    .with_keywords(&[Keyword::FirstStrike])
    // Rule 118.7a.
    .with_ability(Ability::Static(StaticAbility::CostReduction {
        spells: ObjectFilter::spell()
            .color(Color::Black)
            .color(Color::Green),
        amount: 1,
        per: None,
    }))
}
