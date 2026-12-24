use crate::helpers::*;
use crate::ids::THE_CROWD_GOES_WILD;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// The Crowd Goes Wild: Assist (Another player can pay up to {X} of this spell's cost. You choose the value of X.)
// Support X. (Put a +1/+1 counter on each of up to X target creatures.)
// Each creature with a +1/+1 counter on it gains trample until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(THE_CROWD_GOES_WILD, "The Crowd Goes Wild", "{X}{G}")
        .with_ability(Ability::assist())
        .spell(
            vec![TargetSpec::creature().up_to_x()],
            Effect::seq(vec![
                plus_one_counter_on(Objects::EachTarget),
                Effect::gain_keyword(
                    Objects::Matching(
                        ObjectFilter::creature().with_counter(CounterKind::PlusOnePlusOne),
                    ),
                    Keyword::Trample,
                ),
            ]),
        )
}
