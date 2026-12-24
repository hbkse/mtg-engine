use crate::helpers::*;
use crate::ids::HAPATRAS_MARK;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::*;

// Hapatra's Mark: Target creature you control gains hexproof until end of turn. Remove all -1/-1 counters from it. (A creature with hexproof can't be the target of spells or abilities your opponents control.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(HAPATRAS_MARK, "Hapatra's Mark", "{G}").spell(
        vec![TargetSpec::object(creatures_you_control())],
        Effect::seq(vec![
            Effect::gain_keyword(Objects::Target(0), Keyword::Hexproof),
            Effect::RemoveCounters {
                from: Objects::Target(0),
                counter: CounterKind::MinusOneMinusOne,
                count: Amount::Quantity {
                    of: Objects::Target(0),
                    what: Quantity::Counters(CounterKind::MinusOneMinusOne),
                },
            },
        ]),
    )
}
