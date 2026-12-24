use crate::helpers::*;
use crate::ids::CATAPULT_SQUAD;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Catapult Squad: Tap two untapped Soldiers you control: This creature deals 2 damage to target attacking or blocking creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CATAPULT_SQUAD,
        "Catapult Squad",
        "{1}{W}",
        &["Human", "Soldier"],
        2,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::tap_matching(of_type("Soldier").you_control(), 2)],
            vec![TargetSpec::object(ObjectFilter::creature().in_combat())],
            Effect::damage(2, 0),
        )
        .with_text("Tap two untapped Soldiers you control: This creature deals 2 damage to target attacking or blocking creature."),
    )
}
