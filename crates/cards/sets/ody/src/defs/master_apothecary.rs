use crate::ids::MASTER_APOTHECARY;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Master Apothecary: Tap an untapped Cleric you control: Prevent the next 2 damage that would be dealt to any target this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(MASTER_APOTHECARY, "Master Apothecary", "{W}{W}{W}", &["Human", "Cleric"], 2, 2)
    .with_ability(Ability::activated(vec![Cost::tap_matching(ObjectFilter::permanent().subtype("Cleric").you_control(), 1)], vec![TargetSpec::any_target()], Effect::prevent_next_damage_to_target(0, Amount::Fixed(2))).with_text("Tap an untapped Cleric you control: Prevent the next 2 damage that would be dealt to any target this turn."))
}
