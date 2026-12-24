use crate::ids::GOBLIN_WARCHIEF;
use mtg_engine_core::ability::{Ability, Keyword::Haste, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Goblin Warchief: Goblin spells you cast cost {1} less to cast.
// Goblins you control have haste.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GOBLIN_WARCHIEF,
        "Goblin Warchief",
        "{1}{R}{R}",
        &["Goblin", "Warrior"],
        2,
        2,
    )
    // Rule 118.7a.
    .with_ability(Ability::Static(StaticAbility::CostReduction {
        spells: ObjectFilter::spell().subtype("Goblin"),
        amount: 1,
        per: None,
    }))
    .with_ability(Ability::grant(
        ObjectFilter::permanent().subtype("Goblin").you_control(),
        Haste,
    ))
}
