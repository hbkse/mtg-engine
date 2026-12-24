use crate::ids::SUBTLETY;
use mtg_engine_core::ability::{Ability, Cost, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, LibraryPosition, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Subtlety: Flash
// Flying
// When this creature enters, choose up to one target creature spell or planeswalker spell. Its owner puts it on their choice of the top or bottom of their library.
// Evoke—Exile a blue card from your hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SUBTLETY,
        "Subtlety",
        "{2}{U}{U}",
        &["Elemental", "Incarnation"],
        3,
        3,
    )
    .with_keywords(&[Keyword::Flash, Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![
                TargetSpec::object(
                    ObjectFilter::spell().any_type(&[CardType::Creature, CardType::Planeswalker]),
                )
                .optional(),
            ],
            // It isn't countered: it's moved off the stack.
            Effect::PutIntoLibrary {
                what: Objects::Target(0),
                position: LibraryPosition::OwnerChooses,
            },
        )
        .with_text("When this creature enters, choose up to one target creature spell or planeswalker spell. Its owner puts it on their choice of the top or bottom of their library."),
    )
    .evoke_with(
        "",
        vec![Cost::ExileMatching(
            ObjectFilter::card_in_hand().you_own().color(Color::Blue),
        )],
        "Exile a blue card from your hand",
    )
}
