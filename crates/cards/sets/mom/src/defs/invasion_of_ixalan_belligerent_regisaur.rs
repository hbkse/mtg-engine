use crate::helpers::*;
use crate::ids::INVASION_OF_IXALAN_BELLIGERENT_REGISAUR;
use mtg_engine_core::ability::{
    Ability,
    Keyword::{Indestructible, Trample},
    Trigger,
};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    CardDestination, CardSource, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Invasion of Ixalan: (As a Siege enters, choose an opponent to protect it. You and others can attack it. When it's defeated, exile it, then cast it transformed.)
// When this Siege enters, look at the top five cards of your library. You may reveal a permanent card from among them and put it into your hand. Put the rest on the bottom of your library in a random order.
// // Belligerent Regisaur: Trample
// Whenever you cast a spell, this creature gains indestructible until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::battle(
        INVASION_OF_IXALAN_BELLIGERENT_REGISAUR,
        "Invasion of Ixalan",
        "{1}{G}",
        &["Siege"],
        4,
    )
    .with_ability(
        Ability::when_enters(Effect::ChooseCards {
            chooser: PlayerRef::Controller,
            from: CardSource::TopOfLibrary(5),
            filter: permanent_card(FilterZone::Library),
            min: 0,
            max: 1,
            destination: CardDestination::Hand,
            rest: RestDestination::BottomOfLibraryRandomOrder,
            together: vec![],
        })
        .with_text("When this Siege enters, look at the top five cards of your library. You may reveal a permanent card from among them and put it into your hand. Put the rest on the bottom of your library in a random order."),
    )
    .with_back_face(
        CardDefinition::creature(
            INVASION_OF_IXALAN_BELLIGERENT_REGISAUR,
            "Belligerent Regisaur",
            "",
            &["Dinosaur"],
            4,
            3,
        )
        .with_color_indicator(&[Color::Green])
        .with_keywords(&[Trample])
        .with_ability(
            Ability::triggered(
                Trigger::you_cast(ObjectFilter::spell()),
                vec![],
                Effect::gain_keyword(Objects::This, Indestructible),
            )
            .with_text("Whenever you cast a spell, this creature gains indestructible until end of turn."),
        ),
    )
}
