use crate::ids::FREESTRIDER_LOOKOUT;
use mtg_engine_core::ability::{Ability, Keyword::Reach, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CardDestination, CardSource, Effect, PlayerRef, RestDestination};
use mtg_engine_core::target::ObjectFilter;

// Freestrider Lookout: Reach
// Whenever you commit a crime, look at the top five cards of your library. You may put a land card from among them onto the battlefield tapped. Put the rest on the bottom of your library in a random order. This ability triggers only once each turn. (Targeting opponents, anything they control, and/or cards in their graveyards is a crime.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FREESTRIDER_LOOKOUT,
        "Freestrider Lookout",
        "{2}{G}",
        &["Human", "Rogue"],
        3,
        3,
    )
    .with_keywords(&[Reach])
    // Rule 700.13.
    .with_ability(
        Ability::triggered_once_per_turn(
            Trigger::commits_crime(Who::You),
            vec![],
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::TopOfLibrary(5),
                filter: ObjectFilter::card_in_library().with_type(CardType::Land),
                min: 0,
                max: 1,
                destination: CardDestination::BattlefieldTapped,
                rest: RestDestination::BottomOfLibraryRandomOrder,
                together: vec![],
            },
        )
        .with_text("Whenever you commit a crime, look at the top five cards of your library. You may put a land card from among them onto the battlefield tapped. Put the rest on the bottom of your library in a random order. This ability triggers only once each turn."),
    )
}
