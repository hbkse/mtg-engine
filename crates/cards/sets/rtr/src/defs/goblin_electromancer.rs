use crate::helpers::*;
use crate::ids::GOBLIN_ELECTROMANCER;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;

// Goblin Electromancer: Instant and sorcery spells you cast cost {1} less to cast.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GOBLIN_ELECTROMANCER,
        "Goblin Electromancer",
        "{U}{R}",
        &["Goblin", "Wizard"],
        2,
        2,
    )
    .with_ability(Ability::Static(StaticAbility::CostReduction {
        spells: instant_or_sorcery_spell(),
        amount: 1,
        per: None,
    }))
}
