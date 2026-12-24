use crate::ids::BUILT_TO_LAST;
use mtg_engine_core::ability::Keyword::Indestructible;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, Predicate, TargetSpec};

// Built to Last: Target creature gets +2/+2 until end of turn. If it's an artifact creature, it gains indestructible until end of turn. (Damage and effects that say "destroy" don't destroy it.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(BUILT_TO_LAST, "Built to Last", "{W}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::pump(0, 2, 2),
            Effect::when(
                Condition::Matches {
                    what: Objects::Target(0),
                    filter: ObjectFilter::creature()
                        .with(Predicate::Type(vec![CardType::Artifact])),
                },
                Effect::gain_keyword(Objects::Target(0), Indestructible),
            ),
        ]),
    )
}
