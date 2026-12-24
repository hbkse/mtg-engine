use crate::ids::WATCHER_FOR_TOMORROW;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Watcher for Tomorrow: Hideaway 4 (When this creature enters, look at the top four cards of your library, exile one face down, then put the rest on the bottom in a random order.)
// This creature enters tapped.
// When this creature leaves the battlefield, put the exiled card into its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WATCHER_FOR_TOMORROW,
        "Watcher for Tomorrow",
        "{1}{U}",
        &["Human", "Wizard"],
        2,
        1,
    )
    .with_ability(Ability::hideaway(4))
    .with_ability(Ability::enters_tapped())
    .with_ability(
        Ability::triggered(
            Trigger::this_leaves(),
            vec![],
            // Rule 607.2a: the card its hideaway ability exiled.
            Effect::ReturnToHand(Objects::ExiledWithThis),
        )
        .with_text(
            "When this creature leaves the battlefield, put the exiled card into its owner's hand.",
        ),
    )
}
