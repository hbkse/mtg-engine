use crate::helpers::*;
use crate::ids::OPTIMIZATION_ANNEX;
use mtg_engine_core::ability::{Ability, Instead, ProposedEvent, StaticAbility, Who};
use mtg_engine_core::card::{CardDefinition, CardType};

// Optimization Annex: If one or more charge counters would be put on an artifact you control, that many plus one charge counters are put on it instead.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        OPTIMIZATION_ANNEX,
        "Optimization Annex",
        "{1}{U}",
        &["Borg"],
        1,
        3,
    )
    .also_type(CardType::Artifact)
    .with_ability(Ability::Static(StaticAbility::Replace {
        event: ProposedEvent::counters_put(
            artifact().you_control(),
            Some(named("charge")),
            Who::Any,
        ),
        instead: Instead::plus(1),
    }))
}
