use crate::ids::HARPER_RECRUITER;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, CardSource, Effect, PlayerRef, RestDestination};
use mtg_engine_core::target::{ObjectFilter, Together};

// Harper Recruiter: Flying
// Whenever this creature attacks, look at the top four cards of your library. You may reveal a Cleric card, a Rogue card, a Warrior card, and/or a Wizard card from among them and put those cards into your hand. Put the rest on the bottom of your library in a random order.
pub fn card() -> CardDefinition {
    let kinds = || {
        ["Cleric", "Rogue", "Warrior", "Wizard"]
            .map(|t| ObjectFilter::card_in_library().subtype(t))
            .to_vec()
    };
    CardDefinition::creature(
        HARPER_RECRUITER,
        "Harper Recruiter",
        "{2}{W}",
        &["Human", "Warrior"],
        3,
        1,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::when_attacks(Effect::ChooseCards {
            chooser: PlayerRef::Controller,
            from: CardSource::TopOfLibrary(4),
            filter: ObjectFilter::card_in_library().any_of(kinds()),
            min: 0,
            max: 4,
            destination: CardDestination::Hand,
            rest: RestDestination::BottomOfLibraryRandomOrder,
            // At most one card for each of the four.
            together: vec![Together::EachMatchesADifferent(kinds())],
        })
        .with_text("Whenever this creature attacks, look at the top four cards of your library. You may reveal a Cleric card, a Rogue card, a Warrior card, and/or a Wizard card from among them and put those cards into your hand. Put the rest on the bottom of your library in a random order."),
    )
}
