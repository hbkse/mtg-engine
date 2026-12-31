use crate::helpers::*;
use crate::ids::FEARSOME_AWAKENING;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Fearsome Awakening: Return target creature card from your graveyard to the battlefield. If it's a Dragon, put two +1/+1 counters on it.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(FEARSOME_AWAKENING, "Fearsome Awakening", "{4}{B}").spell(
        vec![TargetSpec::object(creature_card_in_your_graveyard())],
        Effect::seq(vec![
            Effect::put_onto_battlefield(Objects::Target(0)).named("entered"),
            Effect::when(
                Condition::Matches {
                    what: Objects::named("entered"),
                    filter: ObjectFilter::permanent().subtype("Dragon"),
                },
                Effect::PutCounters {
                    on: Objects::named("entered"),
                    counter: mtg_engine_core::object::CounterKind::PlusOnePlusOne,
                    count: mtg_engine_core::effect::Amount::Fixed(2),
                },
            ),
        ]),
    )
}
