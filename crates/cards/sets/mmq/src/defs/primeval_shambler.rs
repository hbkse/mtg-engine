use crate::helpers::*;
use crate::ids::PRIMEVAL_SHAMBLER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Primeval Shambler: {B}: This creature gets +1/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PRIMEVAL_SHAMBLER,
        "Primeval Shambler",
        "{4}{B}",
        &["Horror", "Mercenary"],
        3,
        3,
    )
    .with_ability(
        Ability::activated(vec![mana("{B}")], vec![], Effect::pump_self(1, 1))
            .with_text("{B}: This creature gets +1/+1 until end of turn."),
    )
}
