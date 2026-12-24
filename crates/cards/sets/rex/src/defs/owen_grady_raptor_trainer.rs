use crate::helpers::*;
use crate::ids::OWEN_GRADY_RAPTOR_TRAINER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Owen Grady, Raptor Trainer: Partner with Blue, Loyal Raptor
// {T}: Put your choice of a reach, menace, trample, or haste counter on target Dinosaur. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        OWEN_GRADY_RAPTOR_TRAINER,
        "Owen Grady, Raptor Trainer",
        "{1}{R}{G}",
        &["Human", "Soldier", "Scientist"],
        3,
        2,
    )
    .legendary()
    .partner_with("Blue, Loyal Raptor")
    .with_ability(
        Ability::activated_sorcery(
            vec![Cost::Tap],
            vec![TargetSpec::object(
                ObjectFilter::permanent().subtype("Dinosaur"),
            )],
            Effect::ChoiceOf(
                ["reach", "menace", "trample", "haste"]
                    .map(|kind| put_counters(Objects::Target(0), named(kind), 1))
                    .to_vec(),
            ),
        )
        .with_text("{T}: Put your choice of a reach, menace, trample, or haste counter on target Dinosaur. Activate only as a sorcery."),
    )
}
