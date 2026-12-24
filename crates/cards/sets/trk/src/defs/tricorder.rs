use crate::ids::TRICORDER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Tricorder: Equipped creature gets +1/+1.
// Whenever equipped creature attacks, surveil 1. (Look at the top card of your library. You may put it into your graveyard.)
// Equip {1} ({1}: Attach to target creature you control. Equip only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::equipment(TRICORDER, "Tricorder", "{1}", "{1}")
        .with_ability(Ability::anthem(ObjectFilter::attached(), 1, 1))
        .with_ability(
            Ability::triggered(
                Trigger::attacks(ObjectFilter::attached()),
                vec![],
                Effect::surveil(1),
            )
            .with_text("Whenever equipped creature attacks, surveil 1. (Look at the top card of your library. You may put it into your graveyard.)"),
        )
}
