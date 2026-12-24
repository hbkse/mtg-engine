use crate::ids::OSKAR_RUBBISH_RECLAIMER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::target::*;

// Oskar, Rubbish Reclaimer: This spell costs {1} less to cast for each different mana value among cards in your graveyard.
// Whenever you discard a nonland card, you may cast it from your graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        OSKAR_RUBBISH_RECLAIMER,
        "Oskar, Rubbish Reclaimer",
        "{3}{U}{B}",
        &["Human", "Wizard"],
        3,
        3,
    )
    .legendary()
    .with_ability(Ability::CostsLessBy(Amount::Aggregate {
        over: Objects::Matching(ObjectFilter::card_in_graveyard().you_own()),
        what: Aggregate::DistinctManaValues,
    }))
    .with_ability(
        Ability::triggered(
            Trigger::On(
                EventFilter::new(EventKind::Discarded)
                    .by(Who::You)
                    .object(ObjectFilter::in_zone(FilterZone::Any).not_type(CardType::Land)),
            ),
            vec![],
            // Rule 608.2g: cast now, for its costs (ruling); a card
            // discarded elsewhere, or gone since, isn't in the graveyard.
            Effect::may_cast(
                Objects::Matching(
                    ObjectFilter::card_in_graveyard().with(Predicate::Is(Objects::Triggering)),
                ),
                false,
            ),
        )
        .with_text("Whenever you discard a nonland card, you may cast it from your graveyard."),
    )
}
