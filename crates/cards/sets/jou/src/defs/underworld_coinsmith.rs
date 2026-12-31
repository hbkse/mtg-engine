use crate::helpers::*;
use crate::ids::UNDERWORLD_COINSMITH;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, PlayerRef};

// Underworld Coinsmith: Constellation — Whenever this creature or another enchantment you control enters, you gain 1 life.
// {W}{B}, Pay 1 life: Each opponent loses 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        UNDERWORLD_COINSMITH,
        "Underworld Coinsmith",
        "{W}{B}",
        &["Human", "Cleric"],
        2,
        2,
    )
    .also_type(CardType::Enchantment)
    .with_ability(
        Ability::triggered(constellation_with_this(), vec![], Effect::gain_life(1)).with_text(
            "Constellation — Whenever this creature or another enchantment you control enters, you gain 1 life.",
        ),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{W}{B}"), Cost::PayLife(1)],
            vec![],
            lose(1, PlayerRef::EachOpponent),
        )
        .with_text("{W}{B}, Pay 1 life: Each opponent loses 1 life."),
    )
}
