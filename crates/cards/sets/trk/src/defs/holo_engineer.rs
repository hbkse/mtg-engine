use crate::helpers::*;
use crate::ids::HOLO_ENGINEER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Instead, ProposedEvent, StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Holo-Engineer: When this creature enters, create a 3/3 colorless Illusion artifact creature token.
// If one or more tokens would be created under your control, that many 3/3 colorless Illusion artifact creature tokens are created instead.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HOLO_ENGINEER,
        "Holo-Engineer",
        "{2}{G}{G}",
        &["Human", "Artificer"],
        3,
        3,
    )
    .with_ability(
        Ability::when_enters(Effect::create_tokens(
            token("trk", token_ids::ILLUSION_3_3_COLORLESS),
            1,
        ))
        .with_text(
            "When this creature enters, create a 3/3 colorless Illusion artifact creature token.",
        ),
    )
    // Rule 614.1a.
    .with_ability(Ability::Static(StaticAbility::Replace {
        event: ProposedEvent::TokensCreated {
            by: Who::You,
            what: None,
        },
        instead: Instead::CreateTokens(Box::new(token("trk", token_ids::ILLUSION_3_3_COLORLESS))),
    }))
}
