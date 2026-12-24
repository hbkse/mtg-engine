use crate::ids::HERALD_OF_KOZILEK;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Herald of Kozilek: Devoid (This card has no color.)
// Colorless spells you cast cost {1} less to cast.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HERALD_OF_KOZILEK,
        "Herald of Kozilek",
        "{1}{U}{R}",
        &["Eldrazi", "Drone"],
        2,
        4,
    )
    .devoid()
    .with_ability(Ability::Static(StaticAbility::CostReduction {
        spells: ObjectFilter::spell().colorless(),
        amount: 1,
        per: None,
    }))
}
