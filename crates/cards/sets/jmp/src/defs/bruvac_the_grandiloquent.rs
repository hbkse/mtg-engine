use crate::ids::BRUVAC_THE_GRANDILOQUENT;
use mtg_engine_core::ability::{Ability, Instead, ProposedEvent, StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;

// Bruvac the Grandiloquent: If an opponent would mill one or more cards, they mill twice that many cards instead. (To mill a card, a player puts the top card of their library into their graveyard.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BRUVAC_THE_GRANDILOQUENT,
        "Bruvac the Grandiloquent",
        "{2}{U}",
        &["Human", "Advisor"],
        1,
        4,
    )
    .legendary()
    .with_ability(Ability::Static(StaticAbility::Replace {
        event: ProposedEvent::Mill { who: Who::Opponent },
        instead: Instead::Double,
    }))
}
