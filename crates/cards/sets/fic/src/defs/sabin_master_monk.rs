use crate::ids::SABIN_MASTER_MONK;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;

// Sabin, Master Monk: Double strike
// Blitz—{2}{R}{R}, Discard a card. (If you cast this spell for its blitz cost, it gains haste and "When this creature dies, draw a card." Sacrifice it at the beginning of the next end step.)
// You may cast this card from your graveyard using its blitz ability.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SABIN_MASTER_MONK,
        "Sabin, Master Monk",
        "{4}{R}",
        &["Human", "Noble", "Monk"],
        4,
        3,
    )
    .legendary()
    .with_keywords(&[Keyword::DoubleStrike])
    .blitz_with("{2}{R}{R}", vec![Cost::DiscardCard])
    .with_ability(Ability::blitz_from_graveyard())
}
