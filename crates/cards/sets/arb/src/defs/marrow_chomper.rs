use crate::ids::MARROW_CHOMPER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Marrow Chomper: Devour 2 (As this creature enters, you may sacrifice any number of creatures. It enters with twice that many +1/+1 counters on it.)
// When this creature enters, you gain 2 life for each creature it devoured.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MARROW_CHOMPER,
        "Marrow Chomper",
        "{3}{B}{G}",
        &["Zombie", "Lizard"],
        3,
        3,
    )
    .with_ability(Ability::devour(2))
    .with_ability(
        Ability::when_enters(Effect::GainLife {
            player: PlayerRef::Controller,
            amount: Amount::Scaled(
                Box::new(Amount::Quantity {
                    of: Objects::This,
                    what: Quantity::Devoured(ObjectFilter::creature()),
                }),
                2,
            ),
        })
        .with_text("When this creature enters, you gain 2 life for each creature it devoured."),
    )
}
