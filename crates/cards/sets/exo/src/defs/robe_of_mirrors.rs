use crate::ids::ROBE_OF_MIRRORS;
use mtg_engine_core::ability::{Ability, Keyword::Shroud};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Robe of Mirrors: Enchant creature (Target a creature as you cast this. This card enters attached to that creature.)
// Enchanted creature has shroud. (It can't be the target of spells or abilities.)
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        ROBE_OF_MIRRORS,
        "Robe of Mirrors",
        "{U}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::grant(ObjectFilter::attached(), Shroud))
}
