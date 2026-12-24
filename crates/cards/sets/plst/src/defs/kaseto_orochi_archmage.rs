use crate::helpers::*;
use crate::ids::KASETO_OROCHI_ARCHMAGE;
use mtg_engine_core::ability::{Ability, Restriction};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Kaseto, Orochi Archmage: {G}{U}: Target creature can't be blocked this turn. If that creature is a Snake, it gets +2/+2 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(KASETO_OROCHI_ARCHMAGE, "Kaseto, Orochi Archmage", "{1}{G}{U}", &["Snake", "Wizard"], 2, 2)
        .legendary()
        .with_ability(
            Ability::activated(
                vec![mana("{G}{U}")],
                vec![TargetSpec::creature()],
                Effect::seq(vec![
                    Effect::restrict(Objects::Target(0), Restriction::CantBeBlocked),
                    Effect::when(
                        Condition::Matches {
                            what: Objects::Target(0),
                            filter: ObjectFilter::creature().subtype("Snake"),
                        },
                        Effect::pump(0, 2, 2),
                    ),
                ]),
            )
            .with_text("{G}{U}: Target creature can't be blocked this turn. If that creature is a Snake, it gets +2/+2 until end of turn."),
        )
}
