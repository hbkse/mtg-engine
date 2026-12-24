use crate::ids::AZORIUS_PLOY;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{DamageShield, DamageTo, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Azorius Ploy: Prevent all combat damage target creature would deal this turn. Prevent all combat damage that would be dealt to target creature this turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(AZORIUS_PLOY, "Azorius Ploy", "{1}{W}{W}{U}").spell(
        vec![
            TargetSpec::creature(),
            TargetSpec::creature().separate_word(),
        ],
        Effect::seq(vec![
            DamageShield::dealt_by(Objects::Target(0)).combat().effect(),
            DamageShield::to(DamageTo::Target(1)).combat().effect(),
        ]),
    )
}
