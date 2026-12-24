use crate::ids::TATTERMUNGE_MANIAC;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Tattermunge Maniac: This creature attacks each combat if able.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TATTERMUNGE_MANIAC,
        "Tattermunge Maniac",
        "{R/G}",
        &["Goblin", "Warrior"],
        2,
        1,
    )
    // Rule 508.1d.
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::AttacksEachCombatIfAble,
    }))
}
