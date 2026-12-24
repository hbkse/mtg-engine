use crate::helpers::*;
use crate::ids::TOUCH_OF_THE_VOID;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Touch of the Void: Devoid (This card has no color.)
// Touch of the Void deals 3 damage to any target. If a creature dealt damage this way would die this turn, exile it instead.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(TOUCH_OF_THE_VOID, "Touch of the Void", "{2}{R}")
        .devoid()
        .spell(
            vec![TargetSpec::any_target()],
            Effect::seq(vec![
                Effect::damage(3, 0),
                Effect::when(
                    Condition::Matches {
                        what: Objects::Target(0),
                        filter: ObjectFilter::creature(),
                    },
                    exile_instead_of_dying(0),
                ),
            ]),
        )
}
