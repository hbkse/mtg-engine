use crate::helpers::*;
use crate::ids::ORACLE_OF_TRAGEDY;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, LibraryPosition, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Oracle of Tragedy: When this creature enters or dies, choose one —
// • Draw a card, then discard a card.
// • Shuffle up to four target cards with mana value 3 or greater from your graveyard into your library.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ORACLE_OF_TRAGEDY,
        "Oracle of Tragedy",
        "{1}{U}",
        &["Human", "Wizard"],
        1,
        3,
    )
    .with_ability(
        Ability::triggered_modal(
            Trigger::AnyOf(vec![Trigger::this_enters(), Trigger::this_dies()]),
            None,
            vec![
                (vec![], draw_then_discard(1, 1)),
                (
                    vec![TargetSpec::object(
                        ObjectFilter::card_in_graveyard()
                            .you_control()
                            .min_mana_value(3),
                    )
                    .up_to(Amount::Fixed(4))],
                    Effect::PutIntoLibrary {
                        what: Objects::EachTarget,
                        position: LibraryPosition::Shuffled,
                    },
                ),
            ],
            false,
        )
        .with_text("When this creature enters or dies, choose one —\n• Draw a card, then discard a card.\n• Shuffle up to four target cards with mana value 3 or greater from your graveyard into your library."),
    )
}
