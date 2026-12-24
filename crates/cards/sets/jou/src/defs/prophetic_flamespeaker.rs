use crate::helpers::*;
use crate::ids::PROPHETIC_FLAMESPEAKER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::PlayUntil;

// Prophetic Flamespeaker: Double strike, trample
// Whenever this creature deals combat damage to a player, exile the top card of your library. You may play it this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PROPHETIC_FLAMESPEAKER,
        "Prophetic Flamespeaker",
        "{1}{R}{R}",
        &["Human", "Shaman"],
        1,
        3,
    )
    .with_keywords(&[Keyword::DoubleStrike, Keyword::Trample])
    .with_ability(
        Ability::triggered(
            Trigger::this_deals_combat_damage_to_player(),
            vec![],
            may_play_top(1, None, PlayUntil::EndOfTurn),
        )
        .with_text("Whenever this creature deals combat damage to a player, exile the top card of your library. You may play it this turn."),
    )
}
