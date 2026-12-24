use crate::ids::WRATHFUL_RAPTORS;
use mtg_engine_core::ability::{Ability, Keyword::Trample, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Wrathful Raptors: Trample
// Whenever a Dinosaur you control is dealt damage, it deals that much damage to any target that isn't a Dinosaur.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WRATHFUL_RAPTORS,
        "Wrathful Raptors",
        "{4}{R}",
        &["Dinosaur"],
        5,
        5,
    )
    .with_keywords(&[Trample])
    .with_ability(
        Ability::triggered(
            Trigger::dealt_damage(ObjectFilter::permanent().subtype("Dinosaur").you_control()),
            vec![TargetSpec::any_other_target(
                ObjectFilter::permanent().subtype("Dinosaur"),
            )],
            Effect::DealDamage {
                from: Objects::Triggering,
                to: DamageTo::Target(0),
                amount: Amount::EventAmount,
            },
        )
        .with_text("Whenever a Dinosaur you control is dealt damage, it deals that much damage to any target that isn't a Dinosaur."),
    )
}
