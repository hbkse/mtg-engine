use crate::ids::FINAL_FRONTIER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, Effect};
use mtg_engine_core::target::ObjectFilter;

// Final Frontier: Search your library for a basic land card or Planet card, put it onto the battlefield tapped, then shuffle.
// Beam me up {1}{G} (You may cast this card from your graveyard for {1}{G} if you also return a creature you control to its owner's hand. Then exile this spell.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(FINAL_FRONTIER, "Final Frontier", "{2}{G}")
        .spell(
            vec![],
            Effect::search_library(
                ObjectFilter::card_in_library().any_of(vec![
                    ObjectFilter::basic_land_card_in_library(),
                    ObjectFilter::card_in_library().subtype("Planet"),
                ]),
                1,
                CardDestination::BattlefieldTapped,
            ),
        )
        .with_ability(Ability::beam_me_up("{1}{G}"))
}
