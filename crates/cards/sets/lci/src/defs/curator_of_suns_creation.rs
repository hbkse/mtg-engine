use crate::ids::CURATOR_OF_SUNS_CREATION;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};

// Curator of Sun's Creation: Whenever you discover, discover again for the same value. This ability triggers only once each turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CURATOR_OF_SUNS_CREATION,
        "Curator of Sun's Creation",
        "{3}{R}",
        &["Human", "Artificer"],
        3,
        3,
    )
    .with_ability(
        // "The same value": the N discovered, the event's amount.
        Ability::triggered_once_per_turn(
            Trigger::discovers(Who::You),
            vec![],
            Effect::discover(PlayerRef::Controller, Amount::EventAmount),
        )
        .with_text("Whenever you discover, discover again for the same value. This ability triggers only once each turn."),
    )
}
