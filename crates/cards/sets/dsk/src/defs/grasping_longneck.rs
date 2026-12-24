use crate::ids::GRASPING_LONGNECK;
use mtg_engine_core::ability::{Ability, Keyword::Reach};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;

// Grasping Longneck: Reach
// When this creature dies, you gain 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GRASPING_LONGNECK,
        "Grasping Longneck",
        "{2}{G}",
        &["Horror"],
        4,
        2,
    )
    .also_type(CardType::Enchantment)
    .with_keywords(&[Reach])
    .with_ability(
        Ability::when_dies(Effect::gain_life(2))
            .with_text("When this creature dies, you gain 2 life."),
    )
}
