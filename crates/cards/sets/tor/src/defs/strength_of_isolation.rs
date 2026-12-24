use crate::helpers::*;
use crate::ids::STRENGTH_OF_ISOLATION;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Strength of Isolation: Enchant creature
// Enchanted creature gets +1/+2 and has protection from black.
// Madness {W} (If you discard this card, discard it into exile. When you do, cast it for its madness cost or put it into your graveyard.)
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        STRENGTH_OF_ISOLATION,
        "Strength of Isolation",
        "{1}{W}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::anthem(ObjectFilter::attached(), 1, 2))
    .with_ability(attached_has(protection_from(Color::Black)))
    .with_ability(Ability::madness("{W}"))
}
