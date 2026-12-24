use crate::ids::RIPTIDE_CRAB;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Riptide Crab: Vigilance
// When this creature dies, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(RIPTIDE_CRAB, "Riptide Crab", "{1}{W}{U}", &["Crab"], 1, 3)
        .with_keywords(&[Keyword::Vigilance])
        .with_ability(
            Ability::triggered(Trigger::this_dies(), vec![], Effect::draw(1))
                .with_text("When this creature dies, draw a card."),
        )
}
