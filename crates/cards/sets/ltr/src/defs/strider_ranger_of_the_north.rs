use crate::helpers::*;
use crate::ids::STRIDER_RANGER_OF_THE_NORTH;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Strider, Ranger of the North: Landfall — Whenever a land you control enters, target creature gets +1/+1 until end of turn. Then if that creature has power 4 or greater, it gains first strike until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        STRIDER_RANGER_OF_THE_NORTH,
        "Strider, Ranger of the North",
        "{2}{R}{G}",
        &["Human", "Ranger"],
        4,
        4,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            landfall(),
            vec![TargetSpec::creature()],
            Effect::seq(vec![
                Effect::pump(0, 1, 1),
                Effect::when(
                    Condition::Matches {
                        what: Objects::Target(0),
                        filter: ObjectFilter::creature().min_power(4),
                    },
                    Effect::gain_keyword(Objects::Target(0), Keyword::FirstStrike),
                ),
            ]),
        )
        .with_text("Landfall — Whenever a land you control enters, target creature gets +1/+1 until end of turn. Then if that creature has power 4 or greater, it gains first strike until end of turn."),
    )
}
