use crate::helpers::*;
use crate::ids::FERTILE_GROUND;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::ObjectFilter;

// Fertile Ground: Enchant land. Whenever enchanted land is tapped for mana,
// its controller adds an additional one mana of any color.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        FERTILE_GROUND,
        "Fertile Ground",
        "{1}{G}",
        ObjectFilter::permanent().with_type(CardType::Land),
    )
    .with_ability(additional_mana_of_any_color())
}
