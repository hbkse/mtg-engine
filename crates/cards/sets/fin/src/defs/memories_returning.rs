use crate::ids::MEMORIES_RETURNING;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, LibraryPosition, Objects, PlayerRef};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Memories Returning: Reveal the top five cards of your library. Put one of them into your hand. Then choose an opponent. They put one on the bottom of your library. Then you put one into your hand. Then they put one on the bottom of your library. Put the other into your hand.
// Flashback {7}{U}{U}
pub fn card() -> CardDefinition {
    let top = || Objects::TopOfLibrary {
        of: PlayerRef::Controller,
        count: Box::new(Amount::Fixed(5)),
    };
    // Rules 608.2c / 400.7: the revealed cards not yet moved.
    let left = || ObjectFilter::in_zone(FilterZone::Library).among(Objects::named("left"));
    let you_take = || {
        vec![
            Effect::choose_objects(PlayerRef::Controller, left(), 1).named("chosen"),
            Effect::ReturnToHand(Objects::named("chosen")),
        ]
    };
    // Two-player exactness: the chosen opponent is the only one. A card put
    // on the bottom is still in the library, the same object (400.7): it
    // stops being one of those left.
    let they_bottom = || {
        vec![
            Effect::choose_objects(PlayerRef::EachOpponent, left(), 1).named("chosen"),
            Effect::PutIntoLibrary {
                what: Objects::named("chosen"),
                position: LibraryPosition::Bottom,
            },
            Effect::call(
                "left",
                Objects::Matching(left().except(
                    ObjectFilter::in_zone(FilterZone::Library).among(Objects::named("chosen")),
                )),
            ),
        ]
    };
    let mut steps = vec![Effect::Reveal(top()), Effect::call("left", top())];
    steps.extend(you_take());
    steps.extend(they_bottom());
    steps.extend(you_take());
    steps.extend(they_bottom());
    steps.push(Effect::ReturnToHand(Objects::Matching(left())));
    CardDefinition::sorcery(MEMORIES_RETURNING, "Memories Returning", "{2}{U}{U}")
        .spell(vec![], Effect::seq(steps))
        .with_ability(Ability::flashback("{7}{U}{U}"))
}
