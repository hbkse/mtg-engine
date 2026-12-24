use crate::helpers::{delirium, self_static};
use crate::ids::FOUL_WATCHER;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect};
use mtg_engine_core::target::ObjectFilter;

// Foul Watcher: Flying
// When this creature enters, surveil 1. (Look at the top card of your library. You may put that card into your graveyard.)
// Delirium — This creature gets +1/+0 as long as there are four or more card types among cards in your graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FOUL_WATCHER,
        "Foul Watcher",
        "{1}{U}",
        &["Nightmare", "Bird"],
        1,
        2,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::when_enters(Effect::surveil(1)).with_text("When this creature enters, surveil 1."),
    )
    .with_ability(self_static(
        delirium(),
        StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached_self(),
            power: Amount::Fixed(1),
            toughness: Amount::Fixed(0),
        },
    ))
}
