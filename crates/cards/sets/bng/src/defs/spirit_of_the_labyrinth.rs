use crate::ids::SPIRIT_OF_THE_LABYRINTH;
use mtg_engine_core::ability::{Ability, StaticAbility, Who};
use mtg_engine_core::card::{CardDefinition, CardType};

// Spirit of the Labyrinth: Each player can't draw more than one card each turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SPIRIT_OF_THE_LABYRINTH,
        "Spirit of the Labyrinth",
        "{1}{W}",
        &["Spirit"],
        3,
        1,
    )
    .also_type(CardType::Enchantment)
    .with_ability(Ability::Static(StaticAbility::cant_draw_more_than(
        Who::Any,
        1,
    )))
}
