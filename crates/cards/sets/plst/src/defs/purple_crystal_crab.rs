use crate::ids::PURPLE_CRYSTAL_CRAB;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Purple-Crystal Crab: When this creature dies, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PURPLE_CRYSTAL_CRAB,
        "Purple-Crystal Crab",
        "{1}{U}",
        &["Crab"],
        1,
        1,
    )
    .with_ability(
        Ability::triggered(Trigger::this_dies(), vec![], Effect::draw(1))
            .with_text("When this creature dies, draw a card."),
    )
}
