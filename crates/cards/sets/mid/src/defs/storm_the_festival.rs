use crate::helpers::*;
use crate::ids::STORM_THE_FESTIVAL;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, CardSource, Effect, PlayerRef, RestDestination};
use mtg_engine_core::target::FilterZone;

// Storm the Festival: Look at the top five cards of your library. You may put up to two permanent cards with mana value 5 or less from among them onto the battlefield. Put the rest on the bottom of your library in a random order.
// Flashback {7}{G}{G}{G} (You may cast this card from your graveyard for its flashback cost. Then exile it.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(STORM_THE_FESTIVAL, "Storm the Festival", "{3}{G}{G}{G}")
        .with_ability(Ability::flashback("{7}{G}{G}{G}"))
        .spell(
            vec![],
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::TopOfLibrary(5),
                filter: permanent_card(FilterZone::Library).max_mana_value(5),
                min: 0,
                max: 2,
                destination: CardDestination::Battlefield,
                rest: RestDestination::BottomOfLibraryRandomOrder,
                together: vec![],
            },
        )
}
