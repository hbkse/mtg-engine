use crate::helpers::*;
use crate::ids::LOATHSOME_TROLL;
use mtg_engine_core::ability::{Ability, ActivatedAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, LibraryPosition, Objects};

// Loathsome Troll: {3}{G}: Roll a d20. Activate only if this card is in your graveyard.
// 1—9 | Put this card on top of your library.
// 10—19 | Return this card to your hand.
// 20 | Return this card to the battlefield tapped.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LOATHSOME_TROLL,
        "Loathsome Troll",
        "{3}{G}{G}",
        &["Troll"],
        6,
        2,
    )
    // Rules 113.6 / 706.3a.
    .with_ability(
        Ability::Activated(ActivatedAbility {
            from_graveyard: true,
            ..ActivatedAbility::new(
                vec![mana("{3}{G}")],
                vec![],
                Effect::roll_die(
                    20,
                    vec![
                        (
                            1,
                            9,
                            Effect::PutIntoLibrary {
                                what: Objects::This,
                                position: LibraryPosition::Top,
                            },
                        ),
                        (10, 19, Effect::ReturnToHand(Objects::This)),
                        (
                            20,
                            20,
                            Effect::PutOntoBattlefield {
                                what: Objects::This,
                                owner_controls: false,
                                under: None,
                                attached_to: None,
                                tapped: true,
                                counters: vec![],
                            },
                        ),
                    ],
                ),
            )
        })
        .with_text("{3}{G}: Roll a d20. Activate only if this card is in your graveyard."),
    )
}
