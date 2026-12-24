use crate::ids::LLANOWAR_VANGUARD;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Llanowar Vanguard: {T}: This creature gets +0/+4 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LLANOWAR_VANGUARD,
        "Llanowar Vanguard",
        "{2}{G}",
        &["Dryad"],
        1,
        1,
    )
    .with_ability(
        Ability::activated(vec![Cost::Tap], vec![], Effect::pump_self(0, 4))
            .with_text("{T}: This creature gets +0/+4 until end of turn."),
    )
}
