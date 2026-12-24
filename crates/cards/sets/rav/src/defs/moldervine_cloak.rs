use crate::ids::MOLDERVINE_CLOAK;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Moldervine Cloak: Enchant creature
// Enchanted creature gets +3/+3.
// Dredge 2 (If you would draw a card, you may mill two cards instead. If you do, return this card from your graveyard to your hand.)
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        MOLDERVINE_CLOAK,
        "Moldervine Cloak",
        "{2}{G}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::anthem(ObjectFilter::attached(), 3, 3))
    .with_ability(Ability::dredge(2))
}
