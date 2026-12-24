use crate::helpers::*;
use crate::ids::PEREGRIN_TOOK;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost, Instead, ProposedEvent, StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Peregrin Took: If one or more tokens would be created under your control, those tokens plus an additional Food token are created instead. (It's an artifact with "{2}, {T}, Sacrifice this token: You gain 3 life.")
// Sacrifice three Foods: Draw a card.
pub fn card() -> CardDefinition {
    let food = || Cost::SacrificeMatching(ObjectFilter::permanent().subtype("Food").you_control());
    CardDefinition::creature(
        PEREGRIN_TOOK,
        "Peregrin Took",
        "{2}{G}",
        &["Halfling", "Citizen"],
        2,
        3,
    )
    .legendary()
    // Rules 614.1a, 111.1.
    .with_ability(Ability::Static(StaticAbility::Replace {
        event: ProposedEvent::TokensCreated {
            by: Who::You,
            what: None,
        },
        instead: Instead::AlsoCreateToken(Box::new(token("ltr", token_ids::FOOD))),
    }))
    .with_ability(
        Ability::activated(vec![food(), food(), food()], vec![], Effect::draw(1))
            .with_text("Sacrifice three Foods: Draw a card."),
    )
}
