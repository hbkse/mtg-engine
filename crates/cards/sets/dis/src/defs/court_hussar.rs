use crate::helpers::*;
use crate::ids::COURT_HUSSAR;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    CardDestination, CardSource, Condition, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::ObjectFilter;

// Court Hussar: Vigilance
// When this creature enters, look at the top three cards of your library, then put one of them into your hand and the rest on the bottom of your library in any order.
// When this creature enters, sacrifice it unless {W} was spent to cast it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        COURT_HUSSAR,
        "Court Hussar",
        "{2}{U}",
        &["Vedalken", "Knight"],
        1,
        3,
    )
    .with_keywords(&[Keyword::Vigilance])
    .with_ability(
        Ability::when_enters(Effect::ChooseCards {
            chooser: PlayerRef::Controller,
            from: CardSource::TopOfLibrary(3),
            filter: ObjectFilter::card_in_library(),
            min: 1,
            max: 1,
            destination: CardDestination::Hand,
            rest: RestDestination::BottomOfLibraryAnyOrder,
            together: vec![],
        })
        .with_text("When this creature enters, look at the top three cards of your library, then put one of them into your hand and the rest on the bottom of your library in any order."),
    )
    .with_ability(
        Ability::when_enters(Effect::when(
            Condition::Not(Box::new(spent(ManaType::White))),
            Effect::sacrifice(Objects::Matching(ObjectFilter::attached_self())),
        ))
        .with_text("When this creature enters, sacrifice it unless {W} was spent to cast it."),
    )
}
