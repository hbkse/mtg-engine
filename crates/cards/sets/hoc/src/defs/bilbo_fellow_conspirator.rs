use crate::helpers::*;
use crate::ids::BILBO_FELLOW_CONSPIRATOR;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Instead, ProposedEvent, StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Bilbo, Fellow Conspirator: If you would create a Food token, instead create a Food token and a Treasure token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BILBO_FELLOW_CONSPIRATOR,
        "Bilbo, Fellow Conspirator",
        "{2}{G}",
        &["Halfling", "Citizen"],
        2,
        3,
    )
    .legendary() // Rules 614.1a, 111.1.
    .with_ability(Ability::Static(StaticAbility::Replace {
        event: ProposedEvent::TokensCreated {
            by: Who::Any,
            what: Some(ObjectFilter::permanent().you_own().subtype("Food")),
        },
        instead: Instead::AlsoCreateThatMany(Box::new(token("hoc", token_ids::TREASURE))),
    }))
}
