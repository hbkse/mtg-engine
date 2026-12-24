use crate::ids::ENDURANCE;
use mtg_engine_core::ability::{Ability, Cost, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, LibraryPosition, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Endurance: Flash
// Reach
// When this creature enters, up to one target player puts all the cards from their graveyard on the bottom of their library in a random order.
// Evoke—Exile a green card from your hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ENDURANCE, "Endurance", "{1}{G}{G}", &["Elemental", "Incarnation"], 3, 4)
        .with_keywords(&[Keyword::Flash, Keyword::Reach])
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::player().optional()],
                Effect::PutIntoLibrary {
                    what: Objects::Matching(ObjectFilter::card_in_graveyard().controlled_by_target(0)),
                    position: LibraryPosition::BottomInRandomOrder,
                },
            )
            .with_text("When this creature enters, up to one target player puts all the cards from their graveyard on the bottom of their library in a random order."),
        )
        .evoke_with(
            "",
            vec![Cost::ExileMatching(
                ObjectFilter::card_in_hand().you_own().color(Color::Green),
            )],
            "Exile a green card from your hand",
        )
}
