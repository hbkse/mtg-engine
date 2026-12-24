use crate::ids::TRACK_DOWN;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Track Down: Scry 3, then reveal the top card of your library. If it's a creature or land card, draw a card. (To scry 3, look at the top three cards of your library, then put any number of them on the bottom and the rest on top in any order.)
pub fn card() -> CardDefinition {
    let top = || Objects::TopOfLibrary {
        of: PlayerRef::Controller,
        count: Box::new(Amount::Fixed(1)),
    };
    CardDefinition::sorcery(TRACK_DOWN, "Track Down", "{1}{G}").spell(
        vec![],
        Effect::seq(vec![
            Effect::scry(3),
            Effect::Reveal(top()),
            Effect::when(
                Condition::Matches {
                    what: top(),
                    filter: ObjectFilter::card_in_library()
                        .any_type(&[CardType::Creature, CardType::Land]),
                },
                Effect::draw(1),
            ),
        ]),
    )
}
