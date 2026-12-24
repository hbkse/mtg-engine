use crate::ids::GOBLIN_ANARCHOMANCER;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Goblin Anarchomancer: Each spell you cast that's red or green costs {1} less to cast.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GOBLIN_ANARCHOMANCER,
        "Goblin Anarchomancer",
        "{R}{G}",
        &["Goblin", "Shaman"],
        2,
        2,
    )
    .with_ability(Ability::Static(StaticAbility::CostReduction {
        // At least one of the two; {1} less once, even when it's both.
        spells: ObjectFilter::spell().color(Color::Red).color(Color::Green),
        amount: 1,
        per: None,
    }))
}
