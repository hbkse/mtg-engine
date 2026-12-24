use crate::ids::KAALIA_ZENITH_SEEKER;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, CardSource, Effect, PlayerRef, RestDestination};
use mtg_engine_core::target::{ObjectFilter, Together};

// Kaalia, Zenith Seeker: Flying, vigilance
// When Kaalia enters, look at the top six cards of your library. You may reveal an Angel card, a Demon card, and/or a Dragon card from among them and put them into your hand. Put the rest on the bottom of your library in a random order.
pub fn card() -> CardDefinition {
    let kinds: Vec<ObjectFilter> = ["Angel", "Demon", "Dragon"]
        .iter()
        .map(|t| ObjectFilter::card_in_library().subtype(t))
        .collect();
    CardDefinition::creature(
        KAALIA_ZENITH_SEEKER,
        "Kaalia, Zenith Seeker",
        "{R}{W}{B}",
        &["Human", "Cleric"],
        3,
        3,
    )
    .legendary()
    .with_keywords(&[Keyword::Flying, Keyword::Vigilance])
    .with_ability(
        Ability::when_enters(Effect::ChooseCards {
            chooser: PlayerRef::Controller,
            from: CardSource::TopOfLibrary(6),
            filter: ObjectFilter::card_in_library().any_of(kinds.clone()),
            min: 0,
            max: 3,
            destination: CardDestination::Hand,
            rest: RestDestination::BottomOfLibraryRandomOrder,
            // Up to one of each: each chosen card an Angel, a Demon or a
            // Dragon that no other chosen card stands for.
            together: vec![Together::EachMatchesADifferent(kinds)],
        })
        .with_text("When Kaalia enters, look at the top six cards of your library. You may reveal an Angel card, a Demon card, and/or a Dragon card from among them and put them into your hand. Put the rest on the bottom of your library in a random order."),
    )
}
