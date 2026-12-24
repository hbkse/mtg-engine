use crate::ids::AETHERTIDE_WHALE;
use mtg_engine_core::ability::{Ability, Cost, Keyword::Flying};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};

// Aethertide Whale: Flying
// When this creature enters, you get six {E} (energy counters).
// Pay {E}{E}{E}{E}: Return this creature to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AETHERTIDE_WHALE,
        "Aethertide Whale",
        "{4}{U}{U}",
        &["Whale"],
        6,
        4,
    )
    .with_keywords(&[Flying])
    .with_ability(
        Ability::when_enters(Effect::energy(PlayerRef::Controller, 6))
            .with_text("When this creature enters, you get six {E} (energy counters)."),
    )
    .with_ability(
        Ability::activated(
            vec![Cost::PayEnergy(4)],
            vec![],
            Effect::ReturnToHand(Objects::This),
        )
        .with_text("Pay {E}{E}{E}{E}: Return this creature to its owner's hand."),
    )
}
