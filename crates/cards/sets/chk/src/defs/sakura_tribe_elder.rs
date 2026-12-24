use crate::helpers::*;
use crate::ids::SAKURA_TRIBE_ELDER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::CardDestination;

// Sakura-Tribe Elder: Sacrifice this creature: Search your library for a basic land card, put that card onto the battlefield tapped, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SAKURA_TRIBE_ELDER, "Sakura-Tribe Elder", "{1}{G}", &["Snake", "Shaman"], 1, 1)
.with_ability(Ability::activated(vec![Cost::SacrificeThis], vec![], search_basic_lands(1, CardDestination::BattlefieldTapped)).with_text("Sacrifice this creature: Search your library for a basic land card, put that card onto the battlefield tapped, then shuffle."))
}
