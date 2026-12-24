use crate::ids::SETESSAN_STARBREAKER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Setessan Starbreaker: When this creature enters, you may destroy target Aura.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SETESSAN_STARBREAKER,
        "Setessan Starbreaker",
        "{3}{G}",
        &["Human", "Warrior"],
        2,
        1,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(
                ObjectFilter::permanent().subtype("Aura"),
            )],
            Effect::Optional {
                effect: Box::new(Effect::Destroy(Objects::Target(0))),
            },
        )
        .with_text("When this creature enters, you may destroy target Aura."),
    )
}
