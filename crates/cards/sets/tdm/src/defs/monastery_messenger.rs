use crate::ids::MONASTERY_MESSENGER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, LibraryPosition, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Monastery Messenger: Flying, vigilance
// When this creature enters, put up to one target noncreature, nonland card from your graveyard on top of your library.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MONASTERY_MESSENGER,
        "Monastery Messenger",
        "{2/U}{2/R}{2/W}",
        &["Bird", "Scout"],
        2,
        3,
    )
    .with_keywords(&[Keyword::Flying, Keyword::Vigilance])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(
                ObjectFilter::card_in_graveyard()
                    .you_own()
                    .not_type(CardType::Creature)
                    .not_type(CardType::Land),
            )
            .optional()],
            Effect::PutIntoLibrary {
                what: Objects::Target(0),
                position: LibraryPosition::Top,
            },
        )
        .with_text("When this creature enters, put up to one target noncreature, nonland card from your graveyard on top of your library."),
    )
}
