use crate::ids::FURY_CHARM;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Fury Charm: Choose one —
// • Destroy target artifact.
// • Target creature gets +1/+1 and gains trample until end of turn.
// • Remove two time counters from target permanent or suspended card.
pub fn card() -> CardDefinition {
    CardDefinition::instant(FURY_CHARM, "Fury Charm", "{1}{R}").modal(vec![
        (
            vec![TargetSpec::object(
                ObjectFilter::permanent().with_type(CardType::Artifact),
            )],
            Effect::Destroy(Objects::Target(0)),
        ),
        (
            vec![TargetSpec::creature()],
            Effect::seq(vec![
                Effect::pump(0, 1, 1),
                Effect::gain_keyword(Objects::Target(0), Keyword::Trample),
            ]),
        ),
        (
            vec![TargetSpec::object(
                ObjectFilter::in_zone(FilterZone::Any)
                    .any_of(vec![ObjectFilter::permanent(), ObjectFilter::suspended()]),
            )],
            Effect::RemoveCounters {
                from: Objects::Target(0),
                counter: CounterKind::time(),
                count: Amount::Fixed(2),
            },
        ),
    ])
}
