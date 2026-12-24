use crate::helpers::*;
use crate::ids::STONEHANDS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Stonehands: Enchant creature
// Enchanted creature gets +0/+2.
// {R}: Enchanted creature gets +1/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::aura(STONEHANDS, "Stonehands", "{2}{R}", ObjectFilter::creature())
        .with_ability(Ability::anthem(ObjectFilter::attached(), 0, 2))
        .with_ability(
            Ability::activated(
                vec![mana("{R}")],
                vec![],
                Effect::pump(Objects::Attached, 1, 0),
            )
            .with_text("{R}: Enchanted creature gets +1/+0 until end of turn."),
        )
}
