use crate::ids::MOGISS_FAVOR;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Mogis's Favor: Enchant creature
// Enchanted creature gets +2/-1.
// Escape—{2}{B}, Exile two other cards from your graveyard. (You may cast this card from your graveyard for its escape cost.)
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        MOGISS_FAVOR,
        "Mogis's Favor",
        "{B}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::anthem(ObjectFilter::attached(), 2, -1))
    .with_ability(Ability::escape("{2}{B}", 2))
}
