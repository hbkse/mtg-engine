use crate::ids::PATTERN_BUFFER_PRESERVATION;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, CardSource, Effect, PlayerRef, RestDestination};
use mtg_engine_core::target::ObjectFilter;

// Pattern Buffer Preservation: Look at the top two cards of your library. Put one of them into your hand and the other into your graveyard.
// Beam me up {1}{B} (You may cast this card from your graveyard for {1}{B} if you also return a creature you control to its owner's hand. Then exile this spell.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(
        PATTERN_BUFFER_PRESERVATION,
        "Pattern Buffer Preservation",
        "{1}{B}",
    )
    .spell(
        vec![],
        Effect::ChooseCards {
            chooser: PlayerRef::Controller,
            from: CardSource::TopOfLibrary(2),
            filter: ObjectFilter::card_in_library(),
            min: 1,
            max: 1,
            destination: CardDestination::Hand,
            rest: RestDestination::Graveyard,
            together: vec![],
        },
    )
    .with_ability(Ability::beam_me_up("{1}{B}"))
}
