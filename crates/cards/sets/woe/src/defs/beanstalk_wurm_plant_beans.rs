use crate::ids::BEANSTALK_WURM_PLANT_BEANS;
use mtg_engine_core::ability::Keyword::Reach;
use mtg_engine_core::ability::StaticAbility;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Beanstalk Wurm: Reach
// // Plant Beans: You may play an additional land this turn. (Then exile this card. You may cast the creature later from exile.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BEANSTALK_WURM_PLANT_BEANS,
        "Beanstalk Wurm",
        "{4}{G}",
        &["Plant", "Wurm"],
        5,
        4,
    )
    .with_keywords(&[Reach])
    .with_adventure(
        CardDefinition::sorcery(BEANSTALK_WURM_PLANT_BEANS, "Plant Beans", "{1}{G}")
            .with_subtypes(&["Adventure"])
            .spell(
                vec![],
                Effect::this_turn_only(StaticAbility::AdditionalLand),
            ),
    )
}
