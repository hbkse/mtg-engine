use crate::helpers::*;
use crate::ids::GHITU_AMPLIFIER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Ghitu Amplifier: Kicker {2}{U} (You may pay an additional {2}{U} as you cast this spell.)
// When this creature enters, if it was kicked, return target creature an opponent controls to its owner's hand.
// Whenever you cast an instant or sorcery spell, this creature gets +2/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GHITU_AMPLIFIER,
        "Ghitu Amplifier",
        "{1}{R}",
        &["Human", "Wizard"],
        1,
        2,
    )
    .with_ability(Ability::kicker("{2}{U}"))
    .with_ability(
        Ability::triggered_if(
            Trigger::this_enters(),
            Condition::Kicked,
            vec![TargetSpec::creature().opponent_controls()],
            Effect::ReturnToHand(Objects::Target(0)),
        )
        .with_text("When this creature enters, if it was kicked, return target creature an opponent controls to its owner's hand."),
    )
    .with_ability(
        Ability::triggered(
            you_cast_instant_or_sorcery(),
            vec![],
            Effect::pump_self(2, 0),
        )
        .with_text("Whenever you cast an instant or sorcery spell, this creature gets +2/+0 until end of turn."),
    )
}
