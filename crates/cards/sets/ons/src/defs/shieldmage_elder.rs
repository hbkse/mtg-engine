use crate::helpers::*;
use crate::ids::SHIELDMAGE_ELDER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Shieldmage Elder: Tap two untapped Clerics you control: Prevent all damage target creature would deal this turn.
// Tap two untapped Wizards you control: Prevent all damage target spell would deal this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SHIELDMAGE_ELDER,
        "Shieldmage Elder",
        "{5}{W}",
        &["Human", "Cleric", "Wizard"],
        2,
        3,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::tap_matching(of_type("Cleric").you_control(), 2)],
            vec![TargetSpec::creature()],
            DamageShield::dealt_by(Objects::Target(0)).effect(),
        )
        .with_text("Tap two untapped Clerics you control: Prevent all damage target creature would deal this turn."),
    )
    .with_ability(
        Ability::activated(
            vec![Cost::tap_matching(of_type("Wizard").you_control(), 2)],
            vec![TargetSpec::spell()],
            DamageShield::dealt_by(Objects::Target(0)).effect(),
        )
        .with_text("Tap two untapped Wizards you control: Prevent all damage target spell would deal this turn."),
    )
}
