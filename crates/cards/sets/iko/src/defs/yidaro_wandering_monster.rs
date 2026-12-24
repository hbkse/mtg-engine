use crate::ids::YIDARO_WANDERING_MONSTER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, LibraryPosition, Objects};

// Yidaro, Wandering Monster: Trample, haste
// Cycling {1}{R}
// When you cycle this card, shuffle it into your library from your graveyard. If you've cycled a card named Yidaro, Wandering Monster four or more times this game, put it onto the battlefield from your graveyard instead. (Do this before you draw.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        YIDARO_WANDERING_MONSTER,
        "Yidaro, Wandering Monster",
        "{5}{R}{R}",
        &["Dinosaur", "Turtle"],
        8,
        8,
    )
    .legendary()
    .with_keywords(&[Keyword::Trample, Keyword::Haste])
    .with_ability(Ability::cycling("{1}{R}"))
    .with_ability(
        Ability::triggered(
            Trigger::CycleThis,
            vec![],
            // Rule 702.29a: counted over the whole game, this time included.
            Effect::if_else(
                Condition::AmountAtLeast {
                    amount: Amount::TimesCycledThisGame("Yidaro, Wandering Monster".into()),
                    n: 4,
                },
                Effect::PutOntoBattlefield {
                    what: Objects::This,
                    owner_controls: false,
                    tapped: false,
                    counters: vec![],
                    under: None,
                    attached_to: None,
                },
                Effect::PutIntoLibrary {
                    what: Objects::This,
                    position: LibraryPosition::Shuffled,
                },
            ),
        )
        .with_text("When you cycle this card, shuffle it into your library from your graveyard. If you've cycled a card named Yidaro, Wandering Monster four or more times this game, put it onto the battlefield from your graveyard instead."),
    )
}
