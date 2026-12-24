use crate::ids::GIMLIS_FURY;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::{CardDefinition, Supertype};
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Gimli's Fury: Target creature gets +3/+2 until end of turn. If it's legendary, it also gains trample until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(GIMLIS_FURY, "Gimli's Fury", "{1}{R}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::pump(0, 3, 2),
            Effect::when(
                Condition::Matches {
                    what: Objects::Target(0),
                    filter: ObjectFilter::creature().supertype(Supertype::Legendary),
                },
                Effect::gain_keyword(Objects::Target(0), Keyword::Trample),
            ),
        ]),
    )
}
