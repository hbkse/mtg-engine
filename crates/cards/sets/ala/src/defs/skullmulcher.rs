use crate::ids::SKULLMULCHER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::target::ObjectFilter;

// Skullmulcher: Devour 1 (As this creature enters, you may sacrifice any number of creatures. It enters with that many +1/+1 counters on it.)
// When this creature enters, draw a card for each creature it devoured.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SKULLMULCHER, "Skullmulcher", "{4}{G}", &["Elemental"], 3, 3)
        .with_ability(Ability::devour(1))
        .with_ability(
            Ability::when_enters(Effect::DrawCards {
                player: PlayerRef::Controller,
                count: Amount::Quantity {
                    of: Objects::This,
                    what: Quantity::Devoured(ObjectFilter::creature()),
                },
            })
            .with_text("When this creature enters, draw a card for each creature it devoured."),
        )
}
