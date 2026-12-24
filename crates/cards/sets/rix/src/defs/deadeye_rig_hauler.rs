use crate::ids::DEADEYE_RIG_HAULER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Deadeye Rig-Hauler: Raid — When this creature enters, if you attacked this turn, you may return target creature to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DEADEYE_RIG_HAULER,
        "Deadeye Rig-Hauler",
        "{3}{U}",
        &["Human", "Pirate"],
        3,
        2,
    )
    .with_ability(
        Ability::triggered_if(
            Trigger::this_enters(),
            Condition::you_attacked_this_turn(),
            vec![TargetSpec::creature()],
            Effect::Optional {
                effect: Box::new(Effect::ReturnToHand(Objects::Target(0))),
            },
        )
        .with_text("Raid — When this creature enters, if you attacked this turn, you may return target creature to its owner's hand."),
    )
}
