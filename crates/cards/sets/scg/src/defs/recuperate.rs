use crate::ids::RECUPERATE;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Recuperate: Choose one —
// • You gain 6 life.
// • Prevent the next 6 damage that would be dealt to target creature this turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(RECUPERATE, "Recuperate", "{3}{W}").modal(vec![
        (vec![], Effect::gain_life(6)),
        (
            vec![TargetSpec::creature()],
            Effect::prevent_next_damage_to_target(0, Amount::Fixed(6)),
        ),
    ])
}
