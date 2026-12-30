use crate::helpers::*;
use crate::ids::MOONLIT_MEDITATION;
use mtg_engine_core::ability::{Ability, Instead, ProposedEvent, StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ObjectFilter;

// Moonlit Meditation: Enchant artifact or creature you control
// The first time you would create one or more tokens each turn, you may instead create that many tokens that are copies of enchanted permanent.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        MOONLIT_MEDITATION,
        "Moonlit Meditation",
        "{2}{U}",
        artifact_or_creature().you_control(),
    )
    // Rules 614.1a / 707.2: an optional replacement, asked as the tokens
    // would be created.
    .with_ability(Ability::as_long_as(
        first_token_creation_this_turn(),
        StaticAbility::Replace {
            event: ProposedEvent::TokensCreated {
                by: Who::Any,
                what: Some(ObjectFilter::permanent().you_own()),
            },
            instead: Instead::Optional(Box::new(Instead::CreateTokenCopies(Objects::Attached))),
        },
    ))
}
