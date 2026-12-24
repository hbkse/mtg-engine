use crate::ids::SURGING_MIGHT;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Surging Might: Enchant creature
// Enchanted creature gets +2/+2.
// Ripple 4 (When you cast this spell, you may reveal the top four cards of your library. You may cast spells with the same name as this spell from among those cards without paying their mana costs. Put the rest on the bottom of your library.)
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        SURGING_MIGHT,
        "Surging Might",
        "{2}{G}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::anthem(ObjectFilter::attached(), 2, 2))
    .with_ability(Ability::ripple(4))
}
