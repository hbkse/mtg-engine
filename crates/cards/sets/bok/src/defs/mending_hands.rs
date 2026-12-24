use crate::ids::MENDING_HANDS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect};
use mtg_engine_core::target::TargetSpec;

// Mending Hands: Prevent the next 4 damage that would be dealt to any target this turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(MENDING_HANDS, "Mending Hands", "{W}").spell(
        vec![TargetSpec::any_target()],
        Effect::prevent_next_damage_to_target(0, Amount::Fixed(4)),
    )
}
