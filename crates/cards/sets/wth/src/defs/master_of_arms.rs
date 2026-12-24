use crate::helpers::*;
use crate::ids::MASTER_OF_ARMS;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Master of Arms: First strike
// {1}{W}: Tap target creature blocking this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MASTER_OF_ARMS,
        "Master of Arms",
        "{2}{W}",
        &["Human", "Soldier"],
        2,
        2,
    )
    .with_keywords(&[Keyword::FirstStrike])
    .with_ability(
        Ability::activated(
            vec![mana("{1}{W}")],
            vec![TargetSpec::object(
                ObjectFilter::creature()
                    .in_combat_with_source()
                    .except(ObjectFilter::creature().attacking()),
            )],
            Effect::Tap(Objects::Target(0)),
        )
        .with_text("{1}{W}: Tap target creature blocking this creature."),
    )
}
