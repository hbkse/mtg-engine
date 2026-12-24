use crate::helpers::*;
use crate::ids::CATAPULT_MASTER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Catapult Master: Tap five untapped Soldiers you control: Exile target creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CATAPULT_MASTER,
        "Catapult Master",
        "{3}{W}{W}",
        &["Human", "Soldier"],
        3,
        3,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::tap_matching(of_type("Soldier").you_control(), 5)],
            vec![TargetSpec::creature()],
            Effect::exile(Objects::Target(0)),
        )
        .with_text("Tap five untapped Soldiers you control: Exile target creature."),
    )
}
