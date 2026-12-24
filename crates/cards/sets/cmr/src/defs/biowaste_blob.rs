use crate::helpers::*;
use crate::ids::BIOWASTE_BLOB;
use mtg_engine_core::ability::{Ability, CopyExceptions, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ObjectFilter;

// Biowaste Blob: Oozes you control get +1/+1.
// At the beginning of your upkeep, if you control a commander, create a token that's a copy of this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BIOWASTE_BLOB,
        "Biowaste Blob",
        "{2}{G}{G}",
        &["Ooze"],
        0,
        0,
    )
    .with_ability(Ability::anthem(
        ObjectFilter::permanent().subtype("Ooze").you_control(),
        1,
        1,
    ))
    .with_ability(
        Ability::triggered_if(
            Trigger::your_upkeep(),
            control_at_least(ObjectFilter::permanent().commander(), 1),
            vec![],
            token_copy(Objects::This, CopyExceptions::default()),
        )
        .with_text("At the beginning of your upkeep, if you control a commander, create a token that's a copy of this creature."),
    )
}
