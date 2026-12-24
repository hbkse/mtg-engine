use crate::ids::CHO_ARRIM_BRUISER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Cho-Arrim Bruiser: Whenever this creature attacks, you may tap up to two target creatures.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CHO_ARRIM_BRUISER,
        "Cho-Arrim Bruiser",
        "{5}{W}",
        &["Ogre", "Rebel"],
        3,
        4,
    )
    .with_ability(
        Ability::triggered(
            Trigger::attacks(ObjectFilter::attached_self()),
            vec![TargetSpec::creature().up_to(Amount::Fixed(2))],
            Effect::Optional {
                effect: Box::new(Effect::Tap(Objects::EachTarget)),
            },
        )
        .with_text("Whenever this creature attacks, you may tap up to two target creatures."),
    )
}
