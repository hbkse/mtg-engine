use crate::ids::PARALLEL_LIVES;
use mtg_engine_core::ability::*;
use mtg_engine_core::ability::{ProposedEvent, StaticAbility, Who};
use mtg_engine_core::card::*;

// Parallel Lives: If an effect would create one or more tokens under your control, it creates twice that many of those tokens instead.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(PARALLEL_LIVES, "Parallel Lives", "{3}{G}").with_ability(
        Ability::Static(StaticAbility::Replace {
            event: ProposedEvent::TokensCreated {
                by: Who::You,
                what: None,
            },
            instead: Instead::Double,
        }),
    )
}
