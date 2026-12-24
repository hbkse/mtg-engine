use crate::ids::SOUL_PARRY;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{DamageShield, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Soul Parry: Prevent all damage one or two target creatures would deal this turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SOUL_PARRY, "Soul Parry", "{1}{W}").spell(
        vec![TargetSpec::creature(), TargetSpec::creature().optional()],
        // Rules 609.7, 615.1: one shield per target, each for all the
        // damage that creature would deal (to anything).
        Effect::seq(vec![
            DamageShield::dealt_by(Objects::Target(0)).effect(),
            DamageShield::dealt_by(Objects::Target(1)).effect(),
        ]),
    )
}
