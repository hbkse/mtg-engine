use crate::helpers::*;
use crate::ids::GLINT_WEAVER;
use mtg_engine_core::ability::{Ability, Keyword::Reach, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::TargetSpec;

// Glint Weaver: Reach
// When this creature enters, distribute three +1/+1 counters among one, two, or three target creatures, then you gain life equal to the greatest toughness among creatures you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(GLINT_WEAVER, "Glint Weaver", "{5}{G}{G}", &["Spider"], 3, 3)
        .with_keywords(&[Reach])
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::creature().divided_among_at_most(3, 3)],
                Effect::seq(vec![
                    Effect::PutCounters {
                        on: Objects::EachTarget,
                        counter: CounterKind::PlusOnePlusOne,
                        count: Amount::Listings,
                    },
                    Effect::GainLife {
                        player: PlayerRef::Controller,
                        amount: Amount::Aggregate {
                            over: Objects::Matching(creatures_you_control()),
                            what: Aggregate::GreatestToughness,
                        },
                    },
                ]),
            )
            .with_text("When this creature enters, distribute three +1/+1 counters among one, two, or three target creatures, then you gain life equal to the greatest toughness among creatures you control."),
        )
}
