use crate::helpers::*;
use crate::ids::WAYFARERS_BAUBLE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::CardDestination;

// Wayfarer's Bauble: {2}, {T}, Sacrifice this artifact: Search your library for a basic land card, put that card onto the battlefield tapped, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(WAYFARERS_BAUBLE, "Wayfarer's Bauble", "{1}")
.with_ability(
            Ability::activated(
                vec![mana("{2}"), Cost::Tap, Cost::SacrificeThis],
                vec![],
                search_basic_lands(1, CardDestination::BattlefieldTapped),
            )
            .with_text("{2}, {T}, Sacrifice this artifact: Search your library for a basic land card, put that card onto the battlefield tapped, then shuffle."),
        )
}
