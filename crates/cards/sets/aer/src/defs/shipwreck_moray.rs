use crate::ids::SHIPWRECK_MORAY;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};

// Shipwreck Moray: When this creature enters, you get {E}{E}{E}{E} (four energy counters).
// Pay {E}: This creature gets +2/-2 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SHIPWRECK_MORAY,
        "Shipwreck Moray",
        "{3}{U}",
        &["Fish"],
        0,
        5,
    )
    .with_ability(
        Ability::when_enters(Effect::energy(PlayerRef::Controller, 4))
            .with_text("When this creature enters, you get {E}{E}{E}{E} (four energy counters)."),
    )
    .with_ability(
        Ability::activated(vec![Cost::PayEnergy(1)], vec![], Effect::pump_self(2, -2))
            .with_text("Pay {E}: This creature gets +2/-2 until end of turn."),
    )
}
