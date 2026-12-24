use crate::helpers::*;
use crate::ids::THE_EARTH_CRYSTAL;
use mtg_engine_core::ability::{Ability, Cost, Instead, ProposedEvent, StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// The Earth Crystal: Green spells you cast cost {1} less to cast.
// If one or more +1/+1 counters would be put on a creature you control, twice that many +1/+1 counters are put on that creature instead.
// {4}{G}{G}, {T}: Distribute two +1/+1 counters among one or two target creatures you control.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(THE_EARTH_CRYSTAL, "The Earth Crystal", "{2}{G}{G}")
        .legendary()
        .with_ability(Ability::Static(StaticAbility::CostReduction {
            spells: ObjectFilter::spell().color(Color::Green),
            amount: 1,
            per: None,
        }))
        .with_ability(Ability::Static(StaticAbility::Replace {
            event: ProposedEvent::counters_put(
                creatures_you_control(),
                Some(CounterKind::PlusOnePlusOne),
                Who::Any,
            ),
            instead: Instead::Double,
        }))
        .with_ability(
            Ability::activated(
                vec![mana("{4}{G}{G}"), Cost::Tap],
                vec![
                    TargetSpec::creature()
                        .you_control()
                        .divided_among_at_most(2, 2),
                ],
                Effect::PutCounters {
                    on: Objects::EachTarget,
                    counter: CounterKind::PlusOnePlusOne,
                    count: Amount::Listings,
                },
            )
            .with_text("{4}{G}{G}, {T}: Distribute two +1/+1 counters among one or two target creatures you control."),
        )
}
