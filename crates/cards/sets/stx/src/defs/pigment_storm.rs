use crate::ids::PIGMENT_STORM;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Pigment Storm: Pigment Storm deals 5 damage to target creature. Excess damage is dealt to that creature's controller instead.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(PIGMENT_STORM, "Pigment Storm", "{3}{R}{R}").spell(
        vec![TargetSpec::creature()],
        // Rules 120.4a / 120.10: lethal damage to the creature, the rest to
        // its controller instead, in one damage event.
        Effect::damage_with_excess_to(5, 0, PlayerRef::ControllerOfTarget(0)),
    )
}
