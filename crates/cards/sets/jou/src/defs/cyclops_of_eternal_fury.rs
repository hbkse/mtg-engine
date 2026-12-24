use crate::helpers::*;
use crate::ids::CYCLOPS_OF_ETERNAL_FURY;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};

// Cyclops of Eternal Fury: Creatures you control have haste.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CYCLOPS_OF_ETERNAL_FURY,
        "Cyclops of Eternal Fury",
        "{4}{R}{R}",
        &["Cyclops"],
        5,
        3,
    )
    .also_type(CardType::Enchantment)
    .with_ability(Ability::grant(creatures_you_control(), Keyword::Haste))
}
