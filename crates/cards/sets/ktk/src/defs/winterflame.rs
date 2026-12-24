use crate::ids::WINTERFLAME;

use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Winterflame: Choose one or both —
// • Tap target creature.
// • Winterflame deals 2 damage to target creature.
pub fn card() -> CardDefinition {
    CardDefinition::instant(WINTERFLAME, "Winterflame", "{1}{U}{R}")
        .modal_choose(
            2,
            false,
            vec![
                (
                    vec![TargetSpec::creature()],
                    Effect::Tap(Objects::Target(0)),
                ),
                (vec![TargetSpec::creature()], Effect::damage(2, 0)),
            ],
        )
        .choosing_at_least(1)
}
