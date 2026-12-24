use crate::helpers::*;
use crate::ids::PULSE_OF_THE_FORGE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::effect::DamageTo;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::target::TargetSpec;

// Pulse of the Forge: Pulse of the Forge deals 4 damage to target player or planeswalker. Then if that player or that planeswalker's controller has more life than you, return Pulse of the Forge to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::instant(PULSE_OF_THE_FORGE, "Pulse of the Forge", "{1}{R}{R}").spell(
        vec![TargetSpec::player_or_planeswalker()],
        Effect::seq(vec![
            Effect::damage(4, DamageTo::Target(0)),
            pulse(
                Amount::LifeOf(PlayerRef::TargetOrItsController(0)),
                Amount::LifeOf(PlayerRef::Controller),
            ),
        ]),
    )
}
