use crate::ids::TRANSMOGRANTS_CROWN;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Transmogrant's Crown: Equipped creature gets +2/+0.
// Whenever equipped creature dies, draw a card.
// Equip {2} or {B}
pub fn card() -> CardDefinition {
    CardDefinition::artifact(TRANSMOGRANTS_CROWN, "Transmogrant's Crown", "{2}")
        .with_subtypes(&["Equipment"])
        .with_ability(Ability::anthem(ObjectFilter::attached(), 2, 0))
        .with_ability(
            Ability::triggered(
                Trigger::dies(ObjectFilter::attached()),
                vec![],
                Effect::draw(1),
            )
            .with_text("Whenever equipped creature dies, draw a card."),
        )
        .with_ability(Ability::equip("{2}"))
        .with_ability(Ability::equip("{B}"))
}
