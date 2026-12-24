use crate::helpers::*;
use crate::ids::DUNEDAIN_RANGERS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect};
use mtg_engine_core::target::ObjectFilter;

// Dúnedain Rangers: Landfall — Whenever a land you control enters, if you don't control a Ring-bearer, the Ring tempts you.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DUNEDAIN_RANGERS,
        "Dúnedain Rangers",
        "{3}{G}",
        &["Human", "Ranger"],
        4,
        4,
    )
    .with_ability(
        Ability::triggered_if(
            landfall(),
            Condition::Not(Box::new(you_control_one(
                ObjectFilter::permanent().ring_bearer(true),
            ))),
            vec![],
            Effect::ring_tempts_you(),
        )
        .with_text("Landfall — Whenever a land you control enters, if you don't control a Ring-bearer, the Ring tempts you."),
    )
}
