use crate::helpers::*;
use crate::ids::PORTAL_OF_SANCTUARY;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, Predicate, TargetSpec};

// Portal of Sanctuary: {1}, {T}: Return target creature you control and each Aura attached to it to their owners' hands. Activate only during your turn.
pub fn card() -> CardDefinition {
    let the_creature = || ObjectFilter::permanent().with(Predicate::IsTarget(0));
    CardDefinition::artifact(PORTAL_OF_SANCTUARY, "Portal of Sanctuary", "{2}{U}").with_ability(
        activated(
            vec![mana("{1}"), Cost::Tap],
            vec![TargetSpec::object(ObjectFilter::creature().you_control())],
            // Rule 303.4: the Auras attached to it, returned with it.
            Effect::ReturnToHand(Objects::Matching(ObjectFilter::permanent().any_of(vec![
                the_creature(),
                ObjectFilter::permanent()
                    .subtype("Aura")
                    .attached_to(the_creature()),
            ]))),
            false,
            false,
            Some(Condition::YourTurn),
        )
        .with_text("{1}, {T}: Return target creature you control and each Aura attached to it to their owners' hands. Activate only during your turn."),
    )
}
