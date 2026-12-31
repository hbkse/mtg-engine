use crate::helpers::*;
use crate::ids::THOUGHTRENDER_LAMIA;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::PlayerRef;

// Thoughtrender Lamia: Constellation — Whenever this creature or another enchantment you control enters, each opponent discards a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        THOUGHTRENDER_LAMIA,
        "Thoughtrender Lamia",
        "{4}{B}{B}",
        &["Lamia"],
        5,
        3,
    )
    .also_type(CardType::Enchantment)
    .with_ability(
        Ability::triggered(
            constellation_with_this(),
            vec![],
            discard_for(1, PlayerRef::EachOpponent),
        )
        .with_text("Constellation — Whenever this creature or another enchantment you control enters, each opponent discards a card."),
    )
}
