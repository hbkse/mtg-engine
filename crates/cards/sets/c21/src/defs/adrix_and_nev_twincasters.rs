use crate::ids::ADRIX_AND_NEV_TWINCASTERS;
use mtg_engine_core::ability::{Ability, Instead, ProposedEvent, StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;
// Adrix and Nev, Twincasters: Ward {2} (Whenever this creature becomes the target of a spell or ability an opponent controls, counter it unless that player pays {2}.)
// If one or more tokens would be created under your control, twice that many of those tokens are created instead.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ADRIX_AND_NEV_TWINCASTERS,
        "Adrix and Nev, Twincasters",
        "{2}{G}{U}",
        &["Merfolk", "Wizard"],
        2,
        2,
    )
    .legendary()
    .with_ability(Ability::ward("{2}", 0))
    .with_ability(Ability::Static(StaticAbility::Replace {
        event: ProposedEvent::TokensCreated {
            by: Who::You,
            what: None,
        },
        instead: Instead::Double,
    }))
}
