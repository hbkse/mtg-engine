use crate::helpers::*;
use crate::ids::BLESSED_GHOUL;
use mtg_engine_core::ability::Keyword::*;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Blessed Ghoul: Lifelink {2}{W/B}: Return this card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BLESSED_GHOUL,
        "Blessed Ghoul",
        "{W/B}",
        &["Zombie", "Cleric"],
        1,
        1,
    )
    .with_keywords(&[Lifelink])
    .with_ability(graveyard_ability(
        vec![mana("{2}{W/B}")],
        Effect::ReturnToHand(Objects::This),
        None,
        "{2}{W/B}: Return this card from your graveyard to your hand.",
    ))
}
