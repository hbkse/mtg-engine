use crate::helpers::*;
use crate::ids::FIELD_SURGEON;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect};
use mtg_engine_core::target::TargetSpec;

// Field Surgeon: Tap an untapped creature you control: Prevent the next 1 damage that would be dealt to target creature this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(FIELD_SURGEON, "Field Surgeon", "{1}{W}", &["Human", "Cleric"], 1, 1)
.with_ability(Ability::activated(vec![Cost::tap_matching(creatures_you_control(), 1)], vec![TargetSpec::creature()], Effect::prevent_next_damage_to_target(0, Amount::Fixed(1))).with_text("Tap an untapped creature you control: Prevent the next 1 damage that would be dealt to target creature this turn."))
}
