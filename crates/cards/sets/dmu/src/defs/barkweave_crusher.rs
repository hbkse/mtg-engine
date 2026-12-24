use crate::ids::BARKWEAVE_CRUSHER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;

// Barkweave Crusher: Enlist (As this creature attacks, you may tap a nonattacking creature you control without summoning sickness. When you do, add its power to this creature's until end of turn.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BARKWEAVE_CRUSHER,
        "Barkweave Crusher",
        "{3}{G}",
        &["Elemental", "Warrior"],
        2,
        5,
    )
    .with_ability(Ability::enlist())
}
