use crate::ids::UTHROS_PSIONICIST;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Uthros Psionicist: The second spell you cast each turn costs {2} less to cast.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        UTHROS_PSIONICIST,
        "Uthros Psionicist",
        "{2}{U}",
        &["Jellyfish", "Scientist"],
        2,
        4,
    )
    // Rule 118.7a.
    .with_ability(Ability::Static(StaticAbility::CostReduction {
        spells: ObjectFilter::spell().nth_spell_this_turn(2),
        amount: 2,
        per: None,
    }))
}
