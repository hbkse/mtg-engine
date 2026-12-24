use crate::helpers::*;
use crate::ids::KOTH_OF_THE_HOMESTEAD;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Koth of the Homestead: Landfall — Whenever a land you control enters, you gain 1 life.
// Whenever a Plains you control enters, put a +1/+1 counter on target creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KOTH_OF_THE_HOMESTEAD,
        "Koth of the Homestead",
        "{2}{W}",
        &["Human", "Citizen"],
        2,
        3,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::enters(ObjectFilter::permanent().with_type(Land).you_control()),
            vec![],
            Effect::gain_life(1),
        )
        .with_text("Landfall — Whenever a land you control enters, you gain 1 life."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::enters(ObjectFilter::permanent().subtype("Plains").you_control()),
            vec![TargetSpec::creature()],
            plus_one_counter(Objects::Target(0)),
        )
        .with_text("Whenever a Plains you control enters, put a +1/+1 counter on target creature."),
    )
}
