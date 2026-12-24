use crate::helpers::*;
use crate::ids::WITNESS_OF_TOMORROWS;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;

// Witness of Tomorrows: Flying
// {3}{U}: Scry 1.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WITNESS_OF_TOMORROWS,
        "Witness of Tomorrows",
        "{4}{U}",
        &["Sphinx"],
        3,
        4,
    )
    .also_type(CardType::Enchantment)
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::activated(vec![mana("{3}{U}")], vec![], Effect::scry(1))
            .with_text("{3}{U}: Scry 1."),
    )
}
