use crate::ids::ESSENCE_RELIQUARY;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, Predicate, TargetSpec};

// Essence Reliquary: {T}: Return another target permanent you control and all Auras you control attached to it to their owner's hand. Activate only during your turn.
pub fn card() -> CardDefinition {
    let target = || ObjectFilter::permanent().with(Predicate::IsTarget(0));
    CardDefinition::artifact(ESSENCE_RELIQUARY, "Essence Reliquary", "{2}{W}").with_ability(
        Ability::Activated(ActivatedAbility {
            condition: Some(Condition::YourTurn),
            ..ActivatedAbility::new(
                vec![Cost::Tap],
                vec![TargetSpec::object(
                    ObjectFilter::permanent().you_control().other(),
                )],
                // One instruction: they all return at the same time.
                Effect::ReturnToHand(Objects::Matching(ObjectFilter::permanent().any_of(vec![
                    target(),
                    ObjectFilter::permanent()
                        .subtype("Aura")
                        .you_control()
                        .attached_to(target()),
                ]))),
            )
        })
        .with_text("{T}: Return another target permanent you control and all Auras you control attached to it to their owner's hand. Activate only during your turn."),
    )
}
