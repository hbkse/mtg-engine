use crate::ids::WALL_OF_RESISTANCE;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// Wall of Resistance: Defender (This creature can't attack.)
// Flying
// At the beginning of each end step, if this creature was dealt damage this turn, put a +0/+1 counter on it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WALL_OF_RESISTANCE,
        "Wall of Resistance",
        "{1}{W}",
        &["Wall"],
        0,
        3,
    )
    .with_keywords(&[Keyword::Defender, Keyword::Flying])
    .with_ability(
        Ability::triggered_if(
            Trigger::step_begins(Step::End, Who::Any),
            Condition::Matches {
                what: Objects::This,
                filter: ObjectFilter::permanent().was_dealt_damage_this_turn(),
            },
            vec![],
            Effect::PutCounters {
                on: Objects::This,
                counter: CounterKind::power_toughness(0, 1),
                count: Amount::Fixed(1),
            },
        )
        .with_text("At the beginning of each end step, if this creature was dealt damage this turn, put a +0/+1 counter on it."),
    )
}
