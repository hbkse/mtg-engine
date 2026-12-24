use crate::helpers::*;
use crate::ids::SHIELDS_UP;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Shields Up!: Target artifact or creature you control gains hexproof and indestructible until end of turn. If it's a creature, put a +1/+1 counter on it. (It can't be the target of spells or abilities your opponents control. Damage and effects that say "destroy" don't destroy it.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(SHIELDS_UP, "Shields Up!", "{1}{W}").spell(
        vec![TargetSpec::object(artifact_or_creature().you_control())],
        Effect::seq(vec![
            Effect::gain_keyword(Objects::Target(0), Keyword::Hexproof),
            Effect::gain_keyword(Objects::Target(0), Keyword::Indestructible),
            // Rule 608.2c: judged as it resolves.
            Effect::when(
                Condition::Matches {
                    what: Objects::Target(0),
                    filter: ObjectFilter::creature(),
                },
                plus_one_counter(Objects::Target(0)),
            ),
        ]),
    )
}
