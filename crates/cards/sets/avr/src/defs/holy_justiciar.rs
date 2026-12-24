use crate::helpers::*;
use crate::ids::HOLY_JUSTICIAR;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Holy Justiciar: {2}{W}, {T}: Tap target creature. If that creature is a Zombie, exile it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HOLY_JUSTICIAR,
        "Holy Justiciar",
        "{3}{W}",
        &["Human", "Cleric"],
        2,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{2}{W}"), Cost::Tap],
            vec![TargetSpec::creature()],
            Effect::seq(vec![
                Effect::Tap(Objects::Target(0)),
                Effect::when(
                    Condition::Matches {
                        what: Objects::Target(0),
                        filter: ObjectFilter::in_zone(FilterZone::Any).subtype("Zombie"),
                    },
                    Effect::exile(Objects::Target(0)),
                ),
            ]),
        )
        .with_text("{2}{W}, {T}: Tap target creature. If that creature is a Zombie, exile it."),
    )
}
