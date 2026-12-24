use crate::ids::INTERDISCIPLINARY_MASCOT;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, CardSource, Effect, PlayerRef, RestDestination};
use mtg_engine_core::target::ObjectFilter;

// Interdisciplinary Mascot: Convoke (Your creatures can help cast this spell. Each creature you tap while casting this spell pays for {1} or one mana of that creature's color.)
// Ward {3}
// When this creature enters, look at the top four cards of your library. Put one of them into your hand and the rest on the bottom of your library in a random order.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        INTERDISCIPLINARY_MASCOT,
        "Interdisciplinary Mascot",
        "{6}{U}{U}",
        &["Elemental", "Fractal"],
        5,
        5,
    )
    .with_keywords(&[Keyword::Convoke])
    .with_ability(Ability::ward("{3}", 0))
    .with_ability(
        Ability::when_enters(Effect::ChooseCards {
            chooser: PlayerRef::Controller,
            from: CardSource::TopOfLibrary(4),
            filter: ObjectFilter::card_in_library(),
            min: 1,
            max: 1,
            destination: CardDestination::Hand,
            rest: RestDestination::BottomOfLibraryRandomOrder,
            together: vec![],
        })
        .with_text("When this creature enters, look at the top four cards of your library. Put one of them into your hand and the rest on the bottom of your library in a random order."),
    )
}
