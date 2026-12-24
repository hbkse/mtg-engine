use crate::helpers::*;
use crate::ids::EVER_AFTER;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, CharacteristicChanges, Effect, LibraryPosition, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::TargetSpec;

// Ever After: Return up to two target creature cards from your graveyard to the battlefield. Each of those creatures is a black Zombie in addition to its other colors and types. Put Ever After on the bottom of its owner's library.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(EVER_AFTER, "Ever After", "{4}{B}{B}").spell(
        vec![TargetSpec::object(creature_card_in_your_graveyard()).up_to(Amount::Fixed(2))],
        Effect::seq(vec![
            // Rule 611.2e: they're black Zombies as they enter.
            Effect::EntersWith {
                what: Objects::EachTarget,
                changes: CharacteristicChanges {
                    add_colors: vec![Color::Black],
                    add_subtypes: vec!["Zombie".to_string()],
                    ..Default::default()
                },
            },
            Effect::PutOntoBattlefield {
                what: Objects::EachTarget,
                owner_controls: false,
                tapped: false,
                counters: vec![],
                under: None,
                attached_to: None,
            },
            Effect::PutIntoLibrary {
                what: Objects::This,
                position: LibraryPosition::Bottom,
            },
        ]),
    )
}
