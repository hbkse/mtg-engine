use crate::ids::BUILT_TO_SMASH;
use mtg_engine_core::ability::Keyword::Trample;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, Predicate, TargetSpec};

// Built to Smash: Target attacking creature gets +3/+3 until end of turn. If it's an artifact creature, it gains trample until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(BUILT_TO_SMASH, "Built to Smash", "{R}").spell(
        vec![TargetSpec::object(ObjectFilter::creature().attacking())],
        Effect::seq(vec![
            Effect::pump(0, 3, 3),
            Effect::when(
                Condition::Matches {
                    what: Objects::Target(0),
                    filter: ObjectFilter::creature()
                        .with(Predicate::Type(vec![CardType::Artifact])),
                },
                Effect::gain_keyword(Objects::Target(0), Trample),
            ),
        ]),
    )
}
