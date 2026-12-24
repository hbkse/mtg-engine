use crate::helpers::*;
use crate::ids::GANDALF_WANDERING_WIZARD;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, LibraryPosition, Objects, PlayerRef};

// Gandalf, Wandering Wizard: Ward {3} (Whenever this creature becomes the target of a spell or ability an opponent controls, counter it unless that player pays {3}.)
// {6}: Gandalf's owner shuffles him into their library and draws three cards.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GANDALF_WANDERING_WIZARD,
        "Gandalf, Wandering Wizard",
        "{4}{U}",
        &["Avatar", "Wizard"],
        4,
        5,
    )
    .legendary()
    .with_ability(Ability::ward("{3}", 0))
    .with_ability(
        Ability::activated(
            vec![mana("{6}")],
            vec![],
            Effect::seq(vec![
                // Rule 108.3: his owner, whoever controls him.
                Effect::PutIntoLibrary {
                    what: Objects::This,
                    position: LibraryPosition::Shuffled,
                },
                Effect::DrawCards {
                    player: PlayerRef::OwnerOfThis,
                    count: Amount::Fixed(3),
                },
            ]),
        )
        .with_text("{6}: Gandalf's owner shuffles him into their library and draws three cards."),
    )
}
