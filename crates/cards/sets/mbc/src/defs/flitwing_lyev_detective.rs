use crate::helpers::*;
use crate::ids::FLITWING_LYEV_DETECTIVE;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Instead, Keyword, ProposedEvent, StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Flitwing, Lyev Detective: Flying
// If you would create one or more tokens, you may create that many Clue tokens instead. (They're artifacts with "{2}, Sacrifice this token: Draw a card.")
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FLITWING_LYEV_DETECTIVE,
        "Flitwing, Lyev Detective",
        "{2}{U}",
        &["Faerie", "Detective"],
        1,
        1,
    )
    .legendary()
    .with_keywords(&[Keyword::Flying])
    // Rules 614.1a, 616.1: an optional replacement.
    .with_ability(Ability::Static(StaticAbility::Replace {
        event: ProposedEvent::TokensCreated {
            by: Who::Any,
            what: Some(ObjectFilter::permanent().you_own()),
        },
        instead: Instead::Optional(Box::new(Instead::CreateTokens(Box::new(token(
            "mkm",
            token_ids::CLUE,
        ))))),
    }))
}
