use crate::ids::CRAZED_GOBLIN;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Restriction;
use mtg_engine_core::ability::StaticAbility;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Crazed Goblin: This creature attacks each combat if able.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CRAZED_GOBLIN,
        "Crazed Goblin",
        "{R}",
        &["Goblin", "Warrior"],
        1,
        1,
    )
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::AttacksEachCombatIfAble,
    }))
}
