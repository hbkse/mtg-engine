use crate::ids::PARANORMAL_ANALYST;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Paranormal Analyst: Whenever you manifest dread, put a card you put into your graveyard this way into your hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PARANORMAL_ANALYST,
        "Paranormal Analyst",
        "{1}{U}",
        &["Human", "Detective"],
        1,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::manifests_dread(Who::You),
            vec![],
            Effect::ReturnToHand(Objects::Triggering),
        )
        .with_text(
            "Whenever you manifest dread, put a card you put into your graveyard this way into your hand.",
        ),
    )
}
