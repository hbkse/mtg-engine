use crate::ids::DELVERS_TORCH;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Delver's Torch: Equipped creature gets +1/+1.
// Whenever equipped creature attacks, venture into the dungeon. (Enter the first room or advance to the next room.)
// Equip {3} ({3}: Attach to target creature you control. Equip only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::equipment(DELVERS_TORCH, "Delver's Torch", "{1}{W}", "{3}")
        .with_ability(Ability::anthem(ObjectFilter::attached(), 1, 1))
        .with_ability(
            Ability::triggered(
                Trigger::attacks(ObjectFilter::attached()),
                vec![],
                Effect::venture(),
            )
            .with_text("Whenever equipped creature attacks, venture into the dungeon."),
        )
}
