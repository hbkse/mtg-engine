use crate::ids::BLADESTITCHED_SKAAB;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Bladestitched Skaab: Other Zombies you control get +1/+0.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BLADESTITCHED_SKAAB,
        "Bladestitched Skaab",
        "{U}{B}",
        &["Zombie", "Soldier"],
        2,
        3,
    )
    .with_ability(Ability::anthem(
        ObjectFilter::permanent()
            .subtype("Zombie")
            .you_control()
            .other(),
        1,
        0,
    ))
}
