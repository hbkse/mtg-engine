use crate::ids::TAPPING_AT_THE_WINDOW;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CardDestination, CardSource, Effect, PlayerRef, RestDestination};
use mtg_engine_core::target::ObjectFilter;

// Tapping at the Window: Look at the top three cards of your library. You may reveal a creature card from among them and put it into your hand. Put the rest into your graveyard.
// Flashback {2}{G} (You may cast this card from your graveyard for its flashback cost. Then exile it.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(TAPPING_AT_THE_WINDOW, "Tapping at the Window", "{1}{G}")
        .with_ability(Ability::flashback("{2}{G}"))
        .spell(
            vec![],
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::TopOfLibrary(3),
                filter: ObjectFilter::card_in_library().with_type(CardType::Creature),
                min: 0,
                max: 1,
                destination: CardDestination::Hand,
                rest: RestDestination::Graveyard,
                together: vec![],
            },
        )
}
