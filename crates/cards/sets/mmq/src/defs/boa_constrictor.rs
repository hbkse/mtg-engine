use crate::ids::BOA_CONSTRICTOR;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Boa Constrictor: {T}: This creature gets +3/+3 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BOA_CONSTRICTOR,
        "Boa Constrictor",
        "{4}{G}",
        &["Snake"],
        3,
        3,
    )
    .with_ability(
        Ability::activated(vec![Cost::Tap], vec![], Effect::pump_self(3, 3))
            .with_text("{T}: This creature gets +3/+3 until end of turn."),
    )
}
