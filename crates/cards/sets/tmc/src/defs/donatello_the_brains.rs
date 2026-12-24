use crate::helpers::*;
use crate::ids::DONATELLO_THE_BRAINS;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Instead, Keyword, ProposedEvent, StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;

// Donatello, the Brains: If one or more tokens would be created under your control, those tokens plus a Mutagen token are created instead.
// Partner—Character select (You can have two commanders if both have this ability.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DONATELLO_THE_BRAINS,
        "Donatello, the Brains",
        "{2}{U}",
        &["Mutant", "Ninja", "Turtle"],
        2,
        4,
    )
    .legendary()
    .with_keywords(&[Keyword::Partner]) // Rules 614.1a, 111.1.
    .with_ability(Ability::Static(StaticAbility::Replace {
        event: ProposedEvent::TokensCreated {
            by: Who::You,
            what: None,
        },
        instead: Instead::AlsoCreateToken(Box::new(token("tmc", token_ids::MUTAGEN))),
    }))
}
