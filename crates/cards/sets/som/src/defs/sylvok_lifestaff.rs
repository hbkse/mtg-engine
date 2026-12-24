use crate::ids::SYLVOK_LIFESTAFF;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Sylvok Lifestaff: Equipped creature gets +1/+0.
// Whenever equipped creature dies, you gain 3 life.
// Equip {1}
pub fn card() -> CardDefinition {
    CardDefinition::equipment(SYLVOK_LIFESTAFF, "Sylvok Lifestaff", "{1}", "{1}")
        .with_ability(Ability::anthem(ObjectFilter::attached(), 1, 0))
        .with_ability(
            Ability::triggered(
                Trigger::dies(ObjectFilter::attached()),
                vec![],
                Effect::gain_life(3),
            )
            .with_text("Whenever equipped creature dies, you gain 3 life."),
        )
}
