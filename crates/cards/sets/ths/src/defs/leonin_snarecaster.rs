use crate::ids::LEONIN_SNARECASTER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Leonin Snarecaster: When this creature enters, you may tap target creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LEONIN_SNARECASTER,
        "Leonin Snarecaster",
        "{1}{W}",
        &["Cat", "Soldier"],
        2,
        1,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::creature()],
            Effect::Optional {
                effect: Box::new(Effect::Tap(Objects::Target(0))),
            },
        )
        .with_text("When this creature enters, you may tap target creature."),
    )
}
