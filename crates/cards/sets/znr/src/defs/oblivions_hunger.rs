use crate::ids::OBLIVIONS_HUNGER;
use mtg_engine_core::ability::Keyword::*;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Oblivion's Hunger: Target creature you control gains indestructible until end of turn. Draw a card if that creature has a +1/+1 counter on it.
pub fn card() -> CardDefinition {
    CardDefinition::instant(OBLIVIONS_HUNGER, "Oblivion's Hunger", "{1}{B}").spell(
        vec![TargetSpec::creature().you_control()],
        Effect::seq(vec![
            Effect::gain_keyword(Objects::Target(0), Indestructible),
            Effect::when(
                Condition::Matches {
                    what: Objects::Target(0),
                    filter: ObjectFilter::creature().with_counter(CounterKind::PlusOnePlusOne),
                },
                Effect::draw(1),
            ),
        ]),
    )
}
