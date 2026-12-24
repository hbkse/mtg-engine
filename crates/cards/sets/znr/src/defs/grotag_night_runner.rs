use crate::helpers::*;
use crate::ids::GROTAG_NIGHT_RUNNER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::PlayUntil;

// Grotag Night-Runner: Whenever this creature deals combat damage to a player, exile the top card of your library. You may play that card this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GROTAG_NIGHT_RUNNER,
        "Grotag Night-Runner",
        "{2}{R}",
        &["Goblin", "Rogue"],
        2,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_deals_combat_damage_to_player(),
            vec![],
            may_play_top(1, None, PlayUntil::EndOfTurn),
        )
        .with_text("Whenever this creature deals combat damage to a player, exile the top card of your library. You may play that card this turn."),
    )
}
