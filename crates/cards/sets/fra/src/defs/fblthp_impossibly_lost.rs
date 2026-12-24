use crate::helpers::*;
use crate::ids::FBLTHP_IMPOSSIBLY_LOST;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, LibraryPosition, Objects};
use mtg_engine_core::target::ObjectFilter;

// Fblthp, Impossibly Lost: When one or more of your opponents are dealt combat damage during your turn, draw two cards. If your library has no cards in it, you win the game. Fblthp's owner shuffles him into their library. (If you draw from an empty library this way, you still win the game.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FBLTHP_IMPOSSIBLY_LOST,
        "Fblthp, Impossibly Lost",
        "{1}{U}",
        &["Homunculus"],
        1,
        1,
    )
    .legendary()
    .with_ability(
        Ability::triggered_if(
            Trigger::players_dealt_combat_damage(Who::Opponent),
            Condition::YourTurn,
            vec![],
            Effect::seq(vec![
                Effect::draw(2),
                // Rule 104.2b: "you win the game" is each opponent
                // losing; it happens before state-based actions would
                // see the empty-library draw (104.3c).
                Effect::when(
                    Condition::AmountEquals {
                        amount: count(ObjectFilter::card_in_library().you_control()),
                        n: 0,
                    },
                    Effect::win_the_game(),
                ),
                Effect::PutIntoLibrary {
                    what: Objects::This,
                    position: LibraryPosition::Shuffled,
                },
            ]),
        )
        .with_text("When one or more of your opponents are dealt combat damage during your turn, draw two cards. If your library has no cards in it, you win the game. Fblthp's owner shuffles him into their library."),
    )
}
