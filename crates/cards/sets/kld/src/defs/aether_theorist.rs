use crate::ids::AETHER_THEORIST;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};

// Aether Theorist: When this creature enters, you get {E}{E}{E} (three energy counters).
// {T}, Pay {E}: Scry 1. (Look at the top card of your library. You may put that card on the bottom.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AETHER_THEORIST,
        "Aether Theorist",
        "{1}{U}",
        &["Vedalken", "Rogue"],
        1,
        3,
    )
    .with_ability(
        Ability::when_enters(Effect::energy(PlayerRef::Controller, 3))
            .with_text("When this creature enters, you get {E}{E}{E} (three energy counters)."),
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Tap, Cost::PayEnergy(1)],
            vec![],
            Effect::scry(1),
        )
        .with_text("{T}, Pay {E}: Scry 1. (Look at the top card of your library. You may put that card on the bottom.)"),
    )
}
