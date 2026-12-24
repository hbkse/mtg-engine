use crate::ids::TAR_FIEND;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Tar Fiend: Devour 2 (As this creature enters, you may sacrifice any number of creatures. It enters with twice that many +1/+1 counters on it.)
// When this creature enters, target player discards a card for each creature it devoured.
pub fn card() -> CardDefinition {
    CardDefinition::creature(TAR_FIEND, "Tar Fiend", "{5}{B}", &["Elemental"], 4, 4)
        .with_ability(Ability::devour(2))
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::player()],
                Effect::Discard {
                    player: PlayerRef::Target(0),
                    count: Some(Amount::Quantity {
                        of: Objects::This,
                        what: Quantity::Devoured(ObjectFilter::creature()),
                    }),
                },
            )
            .with_text(
                "When this creature enters, target player discards a card for each creature it devoured.",
            ),
        )
}
