use crate::ids::SKULLCLAMP;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Skullclamp: Equipped creature gets +1/-1.
// Whenever equipped creature dies, draw two cards.
// Equip {1}
pub fn card() -> CardDefinition {
    CardDefinition::artifact(SKULLCLAMP, "Skullclamp", "{1}")
        .with_subtypes(&["Equipment"])
        .with_ability(Ability::equip("{1}"))
        .with_ability(Ability::anthem(ObjectFilter::attached(), 1, -1))
        .with_ability(
            Ability::triggered(
                Trigger::dies(ObjectFilter::attached()),
                vec![],
                Effect::draw(2),
            )
            .with_text("Whenever equipped creature dies, draw two cards."),
        )
}
