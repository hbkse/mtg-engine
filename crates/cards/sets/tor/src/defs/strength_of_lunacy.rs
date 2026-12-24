use crate::helpers::*;
use crate::ids::STRENGTH_OF_LUNACY;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Strength of Lunacy: Enchant creature
// Enchanted creature gets +2/+1 and has protection from white.
// Madness {B} (If you discard this card, discard it into exile. When you do, cast it for its madness cost or put it into your graveyard.)
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        STRENGTH_OF_LUNACY,
        "Strength of Lunacy",
        "{1}{B}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::anthem(ObjectFilter::attached(), 2, 1))
    .with_ability(attached_has(protection_from(Color::White)))
    .with_ability(Ability::madness("{B}"))
}
