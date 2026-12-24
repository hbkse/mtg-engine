use crate::ids::SHOPKEEPERS_BANE;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Shopkeeper's Bane: Trample
// Whenever this creature attacks, you gain 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SHOPKEEPERS_BANE,
        "Shopkeeper's Bane",
        "{2}{G}",
        &["Badger", "Pest"],
        4,
        2,
    )
    .with_keywords(&[Trample])
    .with_ability(
        Ability::when_attacks(Effect::gain_life(2))
            .with_text("Whenever this creature attacks, you gain 2 life."),
    )
}
