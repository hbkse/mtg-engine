use crate::helpers::*;
use crate::ids::TILONALLIS_KNIGHT;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Tilonalli's Knight: Whenever this creature attacks, if you control a Dinosaur, this creature gets +1/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TILONALLIS_KNIGHT,
        "Tilonalli's Knight",
        "{1}{R}",
        &["Human", "Knight"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered_if(
            Trigger::this_attacks(),
            you_control_one(ObjectFilter::permanent().subtype("Dinosaur").you_control()),
            vec![],
            Effect::pump_self(1, 1),
        )
        .with_text("Whenever this creature attacks, if you control a Dinosaur, this creature gets +1/+1 until end of turn."),
    )
}
