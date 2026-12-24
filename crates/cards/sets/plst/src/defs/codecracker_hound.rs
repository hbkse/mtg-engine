use crate::ids::CODECRACKER_HOUND;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, CardSource, Effect, PlayerRef, RestDestination};
use mtg_engine_core::target::ObjectFilter;

// Codecracker Hound: When this creature enters, look at the top two cards of your library. Put one into your hand and the other into your graveyard.
// Warp {2}{U} (You may cast this card from your hand for its warp cost. Exile this creature at the beginning of the next end step, then you may cast it from exile on a later turn.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CODECRACKER_HOUND,
        "Codecracker Hound",
        "{2}{U}",
        &["Dog"],
        2,
        1,
    )
    .with_ability(
        Ability::when_enters(Effect::ChooseCards {
            chooser: PlayerRef::Controller,
            from: CardSource::TopOfLibrary(2),
            filter: ObjectFilter::card_in_library(),
            min: 1,
            max: 1,
            destination: CardDestination::Hand,
            rest: RestDestination::Graveyard,
            together: vec![],
        })
        .with_text("When this creature enters, look at the top two cards of your library. Put one into your hand and the other into your graveyard."),
    )
    .with_ability(Ability::warp("{2}{U}"))
}
