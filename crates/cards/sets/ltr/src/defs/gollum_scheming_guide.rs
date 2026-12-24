use crate::ids::GOLLUM_SCHEMING_GUIDE;
use mtg_engine_core::ability::{Ability, Restriction, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, LibraryPosition, Objects, PlayerRef};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Gollum, Scheming Guide: Whenever Gollum attacks, look at the top two cards of your library, put them back in any order, then choose land or nonland. An opponent guesses whether the top card of your library is the chosen kind. Reveal that card. If they guessed right, remove Gollum from combat. Otherwise, you draw a card and Gollum can't be blocked this turn.
pub fn card() -> CardDefinition {
    let top = |n| Objects::TopOfLibrary {
        of: PlayerRef::Controller,
        count: Box::new(Amount::Fixed(n)),
    };
    let revealed = |then: Effect| Effect::seq(vec![Effect::Reveal(top(1)), then]);
    let choose = |kind: ObjectFilter| Effect::ChooseKind {
        kind: Box::new(kind.clone()),
        // With an empty library, there's no card to guess right about.
        then: Box::new(Effect::guesses_kind(
            PlayerRef::EachOpponent,
            top(1),
            kind,
            revealed(Effect::seq(vec![
                Effect::draw(1),
                Effect::restrict(Objects::This, Restriction::CantBeBlocked),
            ])),
            revealed(Effect::RemoveFromCombat(Objects::This)),
        )),
    };
    let card = || ObjectFilter::in_zone(FilterZone::Library);
    CardDefinition::creature(
        GOLLUM_SCHEMING_GUIDE,
        "Gollum, Scheming Guide",
        "{1}{B}",
        &["Halfling", "Horror"],
        2,
        1,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![],
            Effect::seq(vec![
                Effect::PutIntoLibrary {
                    what: top(2),
                    position: LibraryPosition::TopInAnyOrder,
                },
                Effect::ChoiceOf(vec![
                    choose(card().with_type(CardType::Land)),
                    choose(card().not_type(CardType::Land)),
                ]),
            ]),
        )
        .with_text("Whenever Gollum attacks, look at the top two cards of your library, put them back in any order, then choose land or nonland. An opponent guesses whether the top card of your library is the chosen kind. Reveal that card. If they guessed right, remove Gollum from combat. Otherwise, you draw a card and Gollum can't be blocked this turn."),
    )
}
