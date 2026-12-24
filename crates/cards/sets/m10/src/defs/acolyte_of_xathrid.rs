use crate::helpers::*;
use crate::ids::ACOLYTE_OF_XATHRID;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::target::TargetSpec;

// Acolyte of Xathrid: {1}{B}, {T}: Target player loses 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ACOLYTE_OF_XATHRID,
        "Acolyte of Xathrid",
        "{B}",
        &["Human", "Cleric"],
        0,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{1}{B}"), Cost::Tap],
            vec![TargetSpec::player()],
            lose(1, PlayerRef::Target(0)),
        )
        .with_text("{1}{B}, {T}: Target player loses 1 life."),
    )
}
