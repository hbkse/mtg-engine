use crate::ids::REVELATION_OF_POWER;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Revelation of Power: Target creature gets +2/+2 until end of turn. If it has a counter on it, it also gains flying and lifelink until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(REVELATION_OF_POWER, "Revelation of Power", "{1}{W}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::pump(0, 2, 2),
            Effect::when(
                Condition::Matches {
                    what: Objects::Target(0),
                    filter: ObjectFilter::in_zone(FilterZone::Any).with_any_counter(),
                },
                Effect::seq(vec![
                    Effect::gain_keyword(Objects::Target(0), Keyword::Flying),
                    Effect::gain_keyword(Objects::Target(0), Keyword::Lifelink),
                ]),
            ),
        ]),
    )
}
