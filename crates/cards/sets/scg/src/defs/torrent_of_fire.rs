use crate::helpers::*;
use crate::ids::TORRENT_OF_FIRE;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Torrent of Fire: Torrent of Fire deals damage to any target equal to the greatest mana value among permanents you control.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(TORRENT_OF_FIRE, "Torrent of Fire", "{3}{R}{R}").spell(
        vec![TargetSpec::any_target()],
        Effect::DealDamage {
            from: Objects::This,
            to: DamageTo::Target(0),
            amount: greatest_mana_value(),
        },
    )
}
