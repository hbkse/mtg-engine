use crate::helpers::*;
use crate::ids::DIVERSIONARY_TACTICS;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Diversionary Tactics: Tap two untapped creatures you control: Tap target creature.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(DIVERSIONARY_TACTICS, "Diversionary Tactics", "{3}{W}")
        .with_ability(
            Ability::activated(
                vec![Cost::tap_matching(creatures_you_control().tapped(false), 2)],
                vec![TargetSpec::creature()],
                Effect::Tap(Objects::Target(0)),
            )
            .with_text("Tap two untapped creatures you control: Tap target creature."),
        )
}
