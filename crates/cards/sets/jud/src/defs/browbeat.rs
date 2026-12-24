use crate::helpers::*;
use crate::ids::BROWBEAT;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Browbeat: Any player may have Browbeat deal 5 damage to them. If no one does, target player draws three cards.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(BROWBEAT, "Browbeat", "{2}{R}").spell(
        vec![TargetSpec::player()],
        unless_any_player_damaged(
            5,
            Effect::DrawCards {
                player: PlayerRef::Target(0),
                count: Amount::Fixed(3),
            },
        ),
    )
}
