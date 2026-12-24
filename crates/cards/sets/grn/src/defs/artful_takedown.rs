use crate::ids::ARTFUL_TAKEDOWN;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Artful Takedown: Choose one or both —
// • Tap target creature.
// • Target creature gets -2/-4 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(ARTFUL_TAKEDOWN, "Artful Takedown", "{2}{U}{B}")
        .modal_choose(
            2,
            false,
            vec![
                (
                    vec![TargetSpec::creature()],
                    Effect::Tap(Objects::Target(0)),
                ),
                (vec![TargetSpec::creature()], Effect::pump(0, -2, -4)),
            ],
        )
        .choosing_at_least(1)
}
