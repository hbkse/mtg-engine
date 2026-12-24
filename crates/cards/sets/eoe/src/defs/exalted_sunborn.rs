use crate::ids::EXALTED_SUNBORN;
use mtg_engine_core::ability::{Ability, Instead, Keyword::*, ProposedEvent, StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;

// Exalted Sunborn: Flying, lifelink
// If one or more tokens would be created under your control, twice that many of those tokens are created instead.
// Warp {1}{W} (You may cast this card from your hand for its warp cost. Exile this creature at the beginning of the next end step, then you may cast it from exile on a later turn.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        EXALTED_SUNBORN,
        "Exalted Sunborn",
        "{3}{W}{W}",
        &["Angel", "Wizard"],
        4,
        5,
    )
    .with_keywords(&[Flying, Lifelink])
    .with_ability(Ability::Static(StaticAbility::Replace {
        event: ProposedEvent::TokensCreated {
            by: Who::You,
            what: None,
        },
        instead: Instead::Double,
    }))
    .with_ability(Ability::warp("{1}{W}"))
}
