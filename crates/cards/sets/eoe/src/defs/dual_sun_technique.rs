use crate::ids::DUAL_SUN_TECHNIQUE;
use mtg_engine_core::ability::Keyword::DoubleStrike;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Dual-Sun Technique: Target creature you control gains double strike until end of turn. If it has a +1/+1 counter on it, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::instant(DUAL_SUN_TECHNIQUE, "Dual-Sun Technique", "{1}{W}").spell(
        vec![TargetSpec::creature().you_control()],
        Effect::seq(vec![
            Effect::gain_keyword(Objects::Target(0), DoubleStrike),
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
