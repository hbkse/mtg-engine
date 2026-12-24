use crate::ids::HALLOW;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::effect::DamageShield;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::target::TargetSpec;

// Hallow: Prevent all damage target spell would deal this turn. You gain life equal to the damage prevented this way.
pub fn card() -> CardDefinition {
    CardDefinition::instant(HALLOW, "Hallow", "{W}").spell(
        vec![TargetSpec::spell()],
        DamageShield::dealt_by(Objects::Target(0))
            .then(Effect::GainLife {
                player: PlayerRef::Controller,
                amount: Amount::EventAmount,
            })
            .effect(),
    )
}
