use crate::ids::ANOINTED_PROCESSION;
use mtg_engine_core::ability::{Ability, Instead, ProposedEvent, StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;

// Anointed Procession: If an effect would create one or more tokens under your control, it creates twice that many of those tokens instead.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(ANOINTED_PROCESSION, "Anointed Procession", "{3}{W}").with_ability(
        Ability::Static(StaticAbility::Replace {
            event: ProposedEvent::TokensCreated {
                by: Who::You,
                what: None,
            },
            instead: Instead::Double,
        }),
    )
}
