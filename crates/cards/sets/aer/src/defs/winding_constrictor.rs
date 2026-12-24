use crate::helpers::*;
use crate::ids::WINDING_CONSTRICTOR;
use mtg_engine_core::ability::{Ability, Instead, ProposedEvent, StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;

// Winding Constrictor: If one or more counters would be put on an artifact or creature you control, that many plus one of each of those kinds of counters are put on that permanent instead.
// If you would get one or more counters, you get that many plus one of each of those kinds of counters instead.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WINDING_CONSTRICTOR,
        "Winding Constrictor",
        "{B}{G}",
        &["Snake"],
        2,
        3,
    )
    // Rule 614.1a: one more of each kind put (122.6).
    .with_ability(Ability::Static(StaticAbility::Replace {
        event: ProposedEvent::counters_put(artifact_or_creature().you_control(), None, Who::any()),
        instead: Instead::plus(1),
    }))
    // Rules 614.1a / 122.6: counters you get (poison, energy, ...).
    .with_ability(Ability::Static(StaticAbility::Replace {
        event: ProposedEvent::counters_put_on_players(None, Who::Any, Who::You),
        instead: Instead::plus(1),
    }))
}
