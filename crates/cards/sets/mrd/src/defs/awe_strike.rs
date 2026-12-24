use crate::ids::AWE_STRIKE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::effect::DamageShield;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::target::TargetSpec;

// Awe Strike: The next time target creature would deal damage this turn, prevent that damage. You gain life equal to the damage prevented this way.
pub fn card() -> CardDefinition {
    CardDefinition::instant(AWE_STRIKE, "Awe Strike", "{W}").spell(
        vec![TargetSpec::creature()],
        DamageShield::dealt_by(Objects::Target(0))
            .next_time()
            .then(Effect::GainLife {
                player: PlayerRef::Controller,
                amount: Amount::EventAmount,
            })
            .effect(),
    )
}
