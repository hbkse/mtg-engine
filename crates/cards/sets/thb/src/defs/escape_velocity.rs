use crate::ids::ESCAPE_VELOCITY;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Escape Velocity: Enchant creature
// Enchanted creature gets +1/+0 and has haste.
// Escape—{1}{R}, Exile two other cards from your graveyard. (You may cast this card from your graveyard for its escape cost.)
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        ESCAPE_VELOCITY,
        "Escape Velocity",
        "{R}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::anthem(ObjectFilter::attached(), 1, 0))
    .with_ability(Ability::grant(ObjectFilter::attached(), Keyword::Haste))
    .with_ability(Ability::escape("{1}{R}", 2))
}
