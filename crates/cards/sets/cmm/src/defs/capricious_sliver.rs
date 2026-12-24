use crate::helpers::*;
use crate::ids::CAPRICIOUS_SLIVER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Capricious Sliver: Sliver creatures you control have "Whenever this creature deals combat damage to a player, exile the top card of your library. You may play that card this turn."
pub fn card() -> CardDefinition {
    CardDefinition::creature(CAPRICIOUS_SLIVER, "Capricious Sliver", "{3}{R}", &["Sliver"], 3, 3).with_ability(have(
        creatures_you_control().subtype("Sliver"),
        Ability::triggered(
            Trigger::this_deals_combat_damage_to_player(),
            vec![],
            may_play_top(1, None, PlayUntil::EndOfTurn),
        )
        .with_text("Whenever this creature deals combat damage to a player, exile the top card of your library. You may play that card this turn."),
    ))
}
