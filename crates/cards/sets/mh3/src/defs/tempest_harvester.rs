use crate::helpers::*;
use crate::ids::TEMPEST_HARVESTER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};

// Tempest Harvester: When this creature enters, you get {E}{E} (two energy counters).
// {T}, Pay {E}: Draw a card, then discard a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TEMPEST_HARVESTER,
        "Tempest Harvester",
        "{1}{U}",
        &["Merfolk", "Wizard"],
        2,
        1,
    )
    .with_ability(
        Ability::when_enters(Effect::energy(PlayerRef::Controller, 2))
            .with_text("When this creature enters, you get {E}{E} (two energy counters)."),
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Tap, Cost::PayEnergy(1)],
            vec![],
            draw_then_discard(1, 1),
        )
        .with_text("{T}, Pay {E}: Draw a card, then discard a card."),
    )
}
