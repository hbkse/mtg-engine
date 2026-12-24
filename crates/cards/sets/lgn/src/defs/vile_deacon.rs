use crate::helpers::*;
use crate::ids::VILE_DEACON;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Vile Deacon: Whenever this creature attacks, it gets +X/+X until end of turn, where X is the number of Clerics on the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VILE_DEACON,
        "Vile Deacon",
        "{2}{B}{B}",
        &["Human", "Cleric"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![],
            pump_by(Objects::This, number_of("Cleric"), number_of("Cleric")),
        )
        .with_text("Whenever this creature attacks, it gets +X/+X until end of turn, where X is the number of Clerics on the battlefield."),
    )
}
