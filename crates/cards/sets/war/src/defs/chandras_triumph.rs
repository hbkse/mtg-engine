use crate::helpers::*;
use crate::ids::CHANDRAS_TRIUMPH;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Chandra's Triumph: Chandra's Triumph deals 3 damage to target creature or planeswalker an opponent controls. Chandra's Triumph deals 5 damage instead if you control a Chandra planeswalker.
pub fn card() -> CardDefinition {
    CardDefinition::instant(CHANDRAS_TRIUMPH, "Chandra's Triumph", "{1}{R}").spell(
        vec![TargetSpec::object(
            creature_or_planeswalker().opponent_controls(),
        )],
        Effect::if_else(
            control_at_least(planeswalkers_you_control().subtype("Chandra"), 1),
            Effect::damage(5, 0),
            Effect::damage(3, 0),
        ),
    )
}
