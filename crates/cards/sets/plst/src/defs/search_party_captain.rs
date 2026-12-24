use crate::ids::SEARCH_PARTY_CAPTAIN;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Who;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect};
use mtg_engine_core::event::{EventFilter, Window};
use mtg_engine_core::target::EventRole;

// Search Party Captain: This spell costs {1} less to cast for each creature you attacked with this turn.
// When this creature enters, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SEARCH_PARTY_CAPTAIN,
        "Search Party Captain",
        "{3}{W}",
        &["Human", "Soldier"],
        2,
        2,
    )
    // Rules 601.2f / 400.7: each creature you attacked with, once however
    // many times it attacked, counted as the spell is cast.
    .with_ability(Ability::CostsLessBy(Amount::CountDistinct {
        event: EventFilter::attacked(Who::You),
        window: Window::ThisTurn,
        role: EventRole::Object,
    }))
    .with_ability(
        Ability::when_enters(Effect::draw(1)).with_text("When this creature enters, draw a card."),
    )
}
