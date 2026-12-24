use crate::ids::LOXODON_SMITER;
use mtg_engine_core::ability::{Ability, Instead, ProposedEvent, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Loxodon Smiter: This spell can't be countered.
// If a spell or ability an opponent controls causes you to discard this card, put it onto the battlefield instead of putting it into your graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LOXODON_SMITER,
        "Loxodon Smiter",
        "{1}{G}{W}",
        &["Elephant", "Soldier"],
        4,
        4,
    )
    .with_ability(Ability::Static(StaticAbility::cant_be_countered(
        ObjectFilter::spell().this(),
    )))
    // Rule 614.1a: a replacement effect that works from the hand.
    .with_ability(Ability::Static(StaticAbility::Replace {
        event: ProposedEvent::Discarded {
            what: ObjectFilter::attached_self(),
            by_opponent: true,
        },
        instead: Instead::PutOntoBattlefield,
    }))
}
