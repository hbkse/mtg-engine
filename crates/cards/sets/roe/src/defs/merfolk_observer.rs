use crate::ids::MERFOLK_OBSERVER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Merfolk Observer: When this creature enters, look at the top card of target player's library.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MERFOLK_OBSERVER,
        "Merfolk Observer",
        "{1}{U}",
        &["Merfolk", "Rogue"],
        2,
        1,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::player()],
            Effect::LookAt {
                what: Objects::TopOfLibrary {
                    of: PlayerRef::Target(0),
                    count: Box::new(Amount::Fixed(1)),
                },
                player: PlayerRef::Controller,
            },
        )
        .with_text("When this creature enters, look at the top card of target player's library."),
    )
}
