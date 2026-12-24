use crate::ids::ARCHITECTS_OF_WILL;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, LibraryPosition, Objects, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Architects of Will: When this creature enters, look at the top three cards of target player's library, then put them back in any order.
// Cycling {U/B} ({U/B}, Discard this card: Draw a card.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ARCHITECTS_OF_WILL,
        "Architects of Will",
        "{2}{U}{B}",
        &["Human", "Wizard"],
        3,
        3,
    )
    .also_type(CardType::Artifact)
    .with_ability(
        Ability::triggered(
            mtg_engine_core::ability::Trigger::this_enters(),
            vec![TargetSpec::player()],
            Effect::PutIntoLibrary {
                what: Objects::TopOfLibrary {
                    of: PlayerRef::Target(0),
                    count: Box::new(Amount::Fixed(3)),
                },
                position: LibraryPosition::TopInAnyOrder,
            },
        )
        .with_text("When this creature enters, look at the top three cards of target player's library, then put them back in any order."),
    )
    .with_ability(Ability::cycling("{U/B}"))
}
