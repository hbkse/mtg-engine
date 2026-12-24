use crate::ids::MINDMOIL;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, LibraryPosition, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Mindmoil: Whenever you cast a spell, put the cards in your hand on the bottom of your library in any order, then draw that many cards.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(MINDMOIL, "Mindmoil", "{4}{R}").with_ability(
        Ability::triggered(
            Trigger::casts(Who::You, ObjectFilter::spell()),
            vec![],
            Effect::seq(vec![
                Effect::PutIntoLibrary {
                    what: Objects::Matching(ObjectFilter::card_in_hand().you_own()),
                    position: LibraryPosition::BottomInAnyOrder,
                }.named("put away"),
                Effect::DrawCards {
                    player: PlayerRef::Controller,
                    count: Amount::named("put away"),
                },
            ]),
        )
        .with_text("Whenever you cast a spell, put the cards in your hand on the bottom of your library in any order, then draw that many cards."),
    )
}
