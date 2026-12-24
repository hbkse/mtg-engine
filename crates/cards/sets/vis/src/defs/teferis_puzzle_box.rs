use crate::ids::TEFERIS_PUZZLE_BOX;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, LibraryPosition, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// Teferi's Puzzle Box: At the beginning of each player's draw step, that player puts the cards in their hand on the bottom of their library in any order, then draws that many cards.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(TEFERIS_PUZZLE_BOX, "Teferi's Puzzle Box", "{4}").with_ability(
        // Rule 401.4: the player putting the cards there orders them (608.2d:
        // "that player" makes the choice); "that many" is how many moved.
        Ability::triggered(
            Trigger::step_begins(Step::Draw, Who::Any),
            vec![],
            Effect::seq(vec![
                Effect::ChosenBy {
                    chooser: PlayerRef::Triggering,
                    effect: Box::new(Effect::PutIntoLibrary {
                        what: Objects::Matching(ObjectFilter::card_in_hand().triggering_player_controls()),
                        position: LibraryPosition::BottomInAnyOrder,
                    }),
                }.named("put away"),
                Effect::DrawCards {
                    player: PlayerRef::Triggering,
                    count: Amount::named("put away"),
                },
            ]),
        )
        .with_text("At the beginning of each player's draw step, that player puts the cards in their hand on the bottom of their library in any order, then draws that many cards."),
    )
}
