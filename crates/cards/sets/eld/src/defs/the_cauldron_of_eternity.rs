use crate::helpers::*;
use crate::ids::THE_CAULDRON_OF_ETERNITY;
use mtg_engine_core::ability::{Ability, Cost, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, LibraryPosition, Objects};
use mtg_engine_core::target::TargetSpec;

// The Cauldron of Eternity: This spell costs {2} less to cast for each creature card in your graveyard.
// Whenever a creature you control dies, put it on the bottom of its owner's library.
// {2}{B}, {T}, Pay 2 life: Return target creature card from your graveyard to the battlefield. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(
        THE_CAULDRON_OF_ETERNITY,
        "The Cauldron of Eternity",
        "{10}{B}{B}",
    )
    .legendary()
    .with_ability(Ability::CostsLess {
        amount: 2,
        per: Some(creature_card_in_your_graveyard()),
        condition: None,
    })
    .with_ability(
        Ability::triggered(
            Trigger::dies(creatures_you_control()),
            vec![],
            Effect::PutIntoLibrary {
                what: Objects::Triggering,
                position: LibraryPosition::Bottom,
            },
        )
        .with_text("Whenever a creature you control dies, put it on the bottom of its owner's library."),
    )
    .with_ability(
        Ability::activated_sorcery(
            vec![mana("{2}{B}"), Cost::Tap, Cost::PayLife(2)],
            vec![TargetSpec::object(creature_card_in_your_graveyard())],
            Effect::PutOntoBattlefield {
                what: Objects::Target(0),
                owner_controls: false,
                tapped: false,
                counters: vec![],
                under: None,
                attached_to: None,
            },
        )
        .with_text("{2}{B}, {T}, Pay 2 life: Return target creature card from your graveyard to the battlefield. Activate only as a sorcery."),
    )
}
