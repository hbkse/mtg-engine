use crate::ids::CURIOUS_CADAVER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Curious Cadaver: Flying
// When you sacrifice a Clue, return this card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CURIOUS_CADAVER,
        "Curious Cadaver",
        "{2}{U}{B}",
        &["Zombie", "Detective"],
        3,
        1,
    )
    .with_keywords(&[Keyword::Flying])
    // Rule 113.6k: it works from the graveyard.
    .with_ability(
        Ability::triggered_from_graveyard(
            Trigger::On(
                EventFilter::new(EventKind::Sacrificed)
                    .by(Who::You)
                    .object(ObjectFilter::in_zone(FilterZone::Any).subtype("Clue")),
            ),
            None,
            vec![],
            Effect::ReturnToHand(Objects::This),
        )
        .with_text("When you sacrifice a Clue, return this card from your graveyard to your hand."),
    )
}
