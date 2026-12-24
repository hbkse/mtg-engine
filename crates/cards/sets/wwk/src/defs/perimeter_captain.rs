use crate::helpers::*;
use crate::ids::PERIMETER_CAPTAIN;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Perimeter Captain: Defender
// Whenever a creature you control with defender blocks, you may gain 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PERIMETER_CAPTAIN,
        "Perimeter Captain",
        "{W}",
        &["Human", "Soldier"],
        0,
        4,
    )
    .with_keywords(&[Keyword::Defender])
    .with_ability(
        Ability::triggered(
            Trigger::Blocks {
                what: creatures_you_control().with_keyword(Keyword::Defender),
                each_creature: false,
                blocked: None,
            },
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::gain_life(2)),
            },
        )
        .with_text("Whenever a creature you control with defender blocks, you may gain 2 life."),
    )
}
