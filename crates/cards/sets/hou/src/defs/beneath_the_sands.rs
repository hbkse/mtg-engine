use crate::helpers::*;
use crate::ids::BENEATH_THE_SANDS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Beneath the Sands: Search your library for a basic land card, put it onto the battlefield tapped, then shuffle.
// Cycling {2} ({2}, Discard this card: Draw a card.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(BENEATH_THE_SANDS, "Beneath the Sands", "{2}{G}")
        .spell(
            vec![],
            search_basic_lands(1, CardDestination::BattlefieldTapped),
        )
        .with_ability(Ability::cycling("{2}"))
}
