use crate::helpers::*;
use crate::ids::DEFY_DEATH;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Defy Death: Return target creature card from your graveyard to the battlefield. If it's an Angel, put two +1/+1 counters on it.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(DEFY_DEATH, "Defy Death", "{3}{W}{W}").spell(
        vec![TargetSpec::object(creature_card_in_your_graveyard())],
        Effect::seq(vec![
            Effect::put_onto_battlefield(Objects::Target(0)).named("entered"),
            Effect::when(
                Condition::Matches {
                    what: Objects::named("entered"),
                    filter: ObjectFilter::permanent().subtype("Angel"),
                },
                Effect::PutCounters {
                    on: Objects::named("entered"),
                    counter: CounterKind::PlusOnePlusOne,
                    count: Amount::Fixed(2),
                },
            ),
        ]),
    )
}
