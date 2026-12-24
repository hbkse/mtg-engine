use crate::ids::SENTINELS_EYES;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Sentinel's Eyes: Enchant creature
// Enchanted creature gets +1/+1 and has vigilance.
// Escape—{W}, Exile two other cards from your graveyard. (You may cast this card from your graveyard for its escape cost.)
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        SENTINELS_EYES,
        "Sentinel's Eyes",
        "{W}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::anthem(ObjectFilter::attached(), 1, 1))
    .with_ability(Ability::grant(ObjectFilter::attached(), Keyword::Vigilance))
    .with_ability(Ability::escape("{W}", 2))
}
