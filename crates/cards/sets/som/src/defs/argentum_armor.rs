use crate::ids::ARGENTUM_ARMOR;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Argentum Armor: Equipped creature gets +6/+6.
// Whenever equipped creature attacks, destroy target permanent.
// Equip {6}
pub fn card() -> CardDefinition {
    CardDefinition::artifact(ARGENTUM_ARMOR, "Argentum Armor", "{6}")
        .with_subtypes(&["Equipment"])
        .with_ability(Ability::anthem(ObjectFilter::attached(), 6, 6))
        .with_ability(
            Ability::triggered(
                Trigger::attacks(ObjectFilter::attached()),
                vec![TargetSpec::object(ObjectFilter::permanent())],
                Effect::Destroy(Objects::Target(0)),
            )
            .with_text("Whenever equipped creature attacks, destroy target permanent."),
        )
        .with_ability(Ability::equip("{6}"))
}
