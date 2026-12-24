use crate::ids::RESCUE_GIRL_FIRST_RESPONDER;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Cost, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Rescue Girl, First Responder: Flying
// {T}: Return another target permanent you control to its owner's hand. Activate only during your turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RESCUE_GIRL_FIRST_RESPONDER,
        "Rescue Girl, First Responder",
        "{2}{W}",
        &["Human", "Cleric"],
        1,
        3,
    )
    .legendary()
    .with_keywords(&[Flying])
    .with_ability(
        Ability::Activated(ActivatedAbility {
            condition: Some(Condition::YourTurn),
            ..ActivatedAbility::new(
                vec![Cost::Tap],
                vec![TargetSpec::permanent().you_control().other()],
                Effect::ReturnToHand(Objects::Target(0)),
            )
        })
        .with_text("{T}: Return another target permanent you control to its owner's hand. Activate only during your turn."),
    )
}
