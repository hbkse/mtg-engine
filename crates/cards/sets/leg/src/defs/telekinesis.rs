use crate::ids::TELEKINESIS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{DamageShield, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Telekinesis: Tap target creature. Prevent all combat damage that would be dealt by that creature this turn. It doesn't untap during its controller's next two untap steps.
pub fn card() -> CardDefinition {
    CardDefinition::instant(TELEKINESIS, "Telekinesis", "{U}{U}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::Tap(Objects::Target(0)),
            DamageShield::dealt_by(Objects::Target(0)).combat().effect(),
            Effect::doesnt_untap_during_next_untap_steps(Objects::Target(0), None, 2),
        ]),
    )
}
