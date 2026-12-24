use crate::ids::ENERGY_BOLT;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Energy Bolt: Choose one —
// • Energy Bolt deals X damage to target player or planeswalker.
// • Target player gains X life.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(ENERGY_BOLT, "Energy Bolt", "{X}{R}{W}").modal(vec![
        (
            vec![TargetSpec::player_or_planeswalker()],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Target(0),
                amount: Amount::X,
            },
        ),
        (
            vec![TargetSpec::player()],
            Effect::GainLife {
                player: PlayerRef::Target(0),
                amount: Amount::X,
            },
        ),
    ])
}
