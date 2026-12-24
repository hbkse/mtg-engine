use crate::ids::OUTLAW_MEDIC;
use mtg_engine_core::ability::{Ability, Keyword::Lifelink};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Outlaw Medic: Lifelink
// When this creature dies, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        OUTLAW_MEDIC,
        "Outlaw Medic",
        "{1}{W}",
        &["Human", "Rogue"],
        1,
        3,
    )
    .with_keywords(&[Lifelink])
    .with_ability(
        Ability::when_dies(Effect::draw(1)).with_text("When this creature dies, draw a card."),
    )
}
