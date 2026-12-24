use crate::ids::LESHRACS_RITE;
use mtg_engine_core::ability::{Ability, Keyword::Swampwalk};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Leshrac's Rite: Enchant creature
// Enchanted creature has swampwalk. (It can't be blocked as long as defending player controls a Swamp.)
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        LESHRACS_RITE,
        "Leshrac's Rite",
        "{B}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::grant(ObjectFilter::attached(), Swampwalk))
}
