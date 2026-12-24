use crate::helpers::*;
use crate::ids::BARREL_DOWN_SOKENZAN;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::effect::DamageTo;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::TargetSpec;

// Barrel Down Sokenzan: Sweep — Return any number of Mountains you control to their owner's hand. Barrel Down Sokenzan deals damage to target creature equal to twice the number of Mountains returned this way.
pub fn card() -> CardDefinition {
    CardDefinition::instant(BARREL_DOWN_SOKENZAN, "Barrel Down Sokenzan", "{2}{R}")
        .with_subtypes(&["Arcane"])
        .spell(
            vec![TargetSpec::creature()],
            Effect::seq(vec![
                sweep("Mountain"),
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Target(0),
                    amount: Amount::Scaled(Box::new(Amount::named("swept")), 2),
                },
            ]),
        )
}
