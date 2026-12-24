use crate::helpers::*;
use crate::ids::ATALAN_JACKAL;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::CardDestination;

// Atalan Jackal: Trample, haste
// Skilled Outrider — Whenever this creature deals combat damage to a player, you may search your library for a basic land card, put it onto the battlefield tapped, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ATALAN_JACKAL, "Atalan Jackal", "{1}{R}{G}", &["Human", "Tyranid", "Scout"], 2, 2)
        .with_keywords(&[Keyword::Trample, Keyword::Haste])
        .with_ability(
            Ability::triggered(
                Trigger::this_deals_combat_damage_to_player(),
                vec![],
                may(search_basic_lands(1, CardDestination::BattlefieldTapped)),
            )
            .with_text("Skilled Outrider — Whenever this creature deals combat damage to a player, you may search your library for a basic land card, put it onto the battlefield tapped, then shuffle."),
        )
}
