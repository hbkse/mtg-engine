use crate::ids::DRAGONLORDS_SERVANT;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Dragonlord's Servant: Dragon spells you cast cost {1} less to cast.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DRAGONLORDS_SERVANT,
        "Dragonlord's Servant",
        "{1}{R}",
        &["Goblin", "Shaman"],
        1,
        3,
    )
    .with_ability(Ability::Static(StaticAbility::CostReduction {
        spells: ObjectFilter::spell().subtype("Dragon"),
        amount: 1,
        per: None,
    }))
}
