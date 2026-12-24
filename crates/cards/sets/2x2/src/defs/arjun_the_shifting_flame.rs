use crate::ids::ARJUN_THE_SHIFTING_FLAME;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, LibraryPosition, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Arjun, the Shifting Flame: Flying
// Whenever you cast a spell, put the cards in your hand on the bottom of your library in any order, then draw that many cards.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ARJUN_THE_SHIFTING_FLAME, "Arjun, the Shifting Flame", "{4}{U}{R}", &["Sphinx", "Wizard"], 5, 5)
        .legendary()
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::triggered(
                Trigger::casts(Who::You, ObjectFilter::spell()),
                vec![],
                Effect::seq(vec![
                    Effect::PutIntoLibrary {
                        what: Objects::Matching(ObjectFilter::card_in_hand().you_own()),
                        position: LibraryPosition::BottomInAnyOrder,
                    }
                    .named("put away"),
                    Effect::DrawCards {
                        player: PlayerRef::Controller,
                        count: Amount::named("put away"),
                    },
                ]),
            )
            .with_text("Whenever you cast a spell, put the cards in your hand on the bottom of your library in any order, then draw that many cards."),
        )
}
