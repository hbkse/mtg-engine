use crate::ids::MOONRISE_CLERIC;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Moonrise Cleric: Flying
// Whenever this creature attacks, you gain 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MOONRISE_CLERIC,
        "Moonrise Cleric",
        "{1}{W/B}{W/B}",
        &["Bat", "Cleric"],
        2,
        3,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(Trigger::this_attacks(), vec![], Effect::gain_life(1))
            .with_text("Whenever this creature attacks, you gain 1 life."),
    )
}
