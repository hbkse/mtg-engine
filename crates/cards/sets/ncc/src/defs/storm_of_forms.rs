use crate::helpers::*;
use crate::ids::STORM_OF_FORMS;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Storm of Forms: When you cast this spell, copy it for each kind of counter among permanents you control. You may choose new targets for the copies.
// Return target nonland permanent to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::instant(STORM_OF_FORMS, "Storm of Forms", "{3}{U}")
        .with_ability(
            Ability::triggered(
                Trigger::you_cast_this_spell(),
                vec![],
                Effect::copy_spell(Objects::Triggering).times(Amount::Aggregate {
                    over: Objects::Matching(ObjectFilter::permanent().you_control()),
                    what: Aggregate::DistinctCounterKinds,
                }),
            )
            .with_text("When you cast this spell, copy it for each kind of counter among permanents you control. You may choose new targets for the copies."),
        )
        .spell(
            vec![TargetSpec::object(nonland_permanent())],
            Effect::ReturnToHand(Objects::Target(0)),
        )
}
