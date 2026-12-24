use crate::ids::A_LITTLE_CHAT;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, CardSource, Effect, PlayerRef, RestDestination};
use mtg_engine_core::target::ObjectFilter;

// A Little Chat: Casualty 1 (As you cast this spell, you may sacrifice a creature with power 1 or greater. When you do, copy this spell.)
// Look at the top two cards of your library. Put one of them into your hand and the other on the bottom of your library.
pub fn card() -> CardDefinition {
    CardDefinition::instant(A_LITTLE_CHAT, "A Little Chat", "{1}{U}")
        .with_ability(Ability::casualty(1))
        .spell(
            vec![],
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::TopOfLibrary(2),
                filter: ObjectFilter::card_in_library(),
                min: 1,
                max: 1,
                destination: CardDestination::Hand,
                rest: RestDestination::BottomOfLibraryAnyOrder,
                together: vec![],
            },
        )
}
