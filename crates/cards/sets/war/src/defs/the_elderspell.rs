use crate::helpers::*;
use crate::ids::THE_ELDERSPELL;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::*;

// The Elderspell: Destroy any number of target planeswalkers. Choose a planeswalker you control. Put two loyalty counters on it for each planeswalker destroyed this way.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(THE_ELDERSPELL, "The Elderspell", "{B}{B}").spell(
        vec![TargetSpec::object(planeswalker()).any_number()],
        Effect::seq(vec![
            Effect::Destroy(Objects::EachTarget).named("destroyed"),
            Effect::choose_objects(PlayerRef::Controller, planeswalkers_you_control(), 1)
                .named("chosen"),
            Effect::PutCounters {
                on: Objects::named("chosen"),
                counter: CounterKind::Loyalty,
                count: Amount::Scaled(
                    Box::new(Amount::Aggregate {
                        over: Objects::named("destroyed"),
                        what: Aggregate::Count,
                    }),
                    2,
                ),
            },
        ]),
    )
}
