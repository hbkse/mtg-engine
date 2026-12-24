use crate::helpers::*;
use crate::ids::FIERY_MANTLE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Fiery Mantle: Enchant creature
// {R}: Enchanted creature gets +1/+0 until end of turn.
// When this Aura is put into a graveyard from the battlefield, return it to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        FIERY_MANTLE,
        "Fiery Mantle",
        "{1}{R}",
        ObjectFilter::creature(),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{R}")],
            vec![],
            Effect::pump(Objects::Attached, 1, 0),
        )
        .with_text("{R}: Enchanted creature gets +1/+0 until end of turn."),
    )
    .with_ability(aura_returns_to_hand())
}
