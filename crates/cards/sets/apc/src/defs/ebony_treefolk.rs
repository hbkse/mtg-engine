use crate::helpers::*;
use crate::ids::EBONY_TREEFOLK;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Ebony Treefolk: {B}{G}: This creature gets +1/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        EBONY_TREEFOLK,
        "Ebony Treefolk",
        "{1}{B}{G}",
        &["Treefolk"],
        3,
        3,
    )
    .with_ability(
        Ability::activated(vec![mana("{B}{G}")], vec![], Effect::pump_self(1, 1))
            .with_text("{B}{G}: This creature gets +1/+1 until end of turn."),
    )
}
