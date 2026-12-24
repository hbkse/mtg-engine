use crate::ids::RED_TIGER_MECHAN;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};

// Red Tiger Mechan: Haste
// Warp {1}{R} (You may cast this card from your hand for its warp cost. Exile this creature at the beginning of the next end step, then you may cast it from exile on a later turn.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RED_TIGER_MECHAN,
        "Red Tiger Mechan",
        "{3}{R}",
        &["Robot", "Cat"],
        3,
        3,
    )
    .also_type(CardType::Artifact)
    .with_keywords(&[Keyword::Haste])
    .with_ability(Ability::warp("{1}{R}"))
}
