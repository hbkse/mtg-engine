use crate::helpers::*;
use crate::ids::GLYPH_OF_DESTRUCTION;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{DamageShield, DamageTo, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Glyph of Destruction: Target blocking Wall you control gets +10/+0 until end of combat. Prevent all damage that would be dealt to it this turn. Destroy it at the beginning of the next end step.
pub fn card() -> CardDefinition {
    CardDefinition::instant(GLYPH_OF_DESTRUCTION, "Glyph of Destruction", "{R}").spell(
        vec![TargetSpec::object(
            ObjectFilter::permanent()
                .subtype("Wall")
                .is_blocking()
                .you_control(),
        )],
        Effect::seq(vec![
            Effect::UntilEndOfCombat(Box::new(Effect::pump(0, 10, 0))),
            DamageShield::to(DamageTo::Target(0)).effect(),
            at_next_end_step(Effect::Destroy(Objects::Target(0))),
        ]),
    )
}
