use crate::ids::HARALD_KING_OF_SKEMFAR;
use mtg_engine_core::ability::{Ability, Keyword::Menace};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, CardSource, Effect, PlayerRef, RestDestination};
use mtg_engine_core::target::ObjectFilter;

// Harald, King of Skemfar: Menace (This creature can't be blocked except by two or more creatures.)
// When Harald enters, look at the top five cards of your library. You may reveal an Elf, Warrior, or Tyvar card from among them and put it into your hand. Put the rest on the bottom of your library in a random order.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HARALD_KING_OF_SKEMFAR,
        "Harald, King of Skemfar",
        "{1}{B}{G}",
        &["Elf", "Warrior"],
        3,
        2,
    )
    .legendary()
    .with_keywords(&[Menace])
    .with_ability(
        Ability::when_enters(Effect::ChooseCards {
            chooser: PlayerRef::Controller,
            from: CardSource::TopOfLibrary(5),
            filter: ObjectFilter::card_in_library()
                .subtype("Elf")
                .subtype("Warrior")
                .subtype("Tyvar"),
            min: 0,
            max: 1,
            destination: CardDestination::Hand,
            rest: RestDestination::BottomOfLibraryRandomOrder,
            together: vec![],
        })
        .with_text("When Harald enters, look at the top five cards of your library. You may reveal an Elf, Warrior, or Tyvar card from among them and put it into your hand. Put the rest on the bottom of your library in a random order."),
    )
}
