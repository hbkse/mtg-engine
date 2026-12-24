use crate::ids::TOMAKUL_HONOR_GUARD;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;

// Tomakul Honor Guard: Ward {2} (Whenever this creature becomes the target of a spell or ability an opponent controls, counter it unless that player pays {2}.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TOMAKUL_HONOR_GUARD,
        "Tomakul Honor Guard",
        "{1}{G}",
        &["Human", "Soldier"],
        3,
        1,
    )
    .with_ability(Ability::ward("{2}", 0))
}
