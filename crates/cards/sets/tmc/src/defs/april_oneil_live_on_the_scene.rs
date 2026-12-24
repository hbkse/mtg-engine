use crate::helpers::*;
use crate::ids::APRIL_ONEIL_LIVE_ON_THE_SCENE;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// April O'Neil, Live on the Scene: Whenever a Mutant, Ninja, or Turtle you control enters, investigate. (Create a Clue token. It's an artifact with "{2}, Sacrifice this token: Draw a card.")
// Partner—Character select
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        APRIL_ONEIL_LIVE_ON_THE_SCENE,
        "April O'Neil, Live on the Scene",
        "{1}{U}",
        &["Human", "Detective"],
        2,
        1,
    )
    .legendary()
    .with_keywords(&[Keyword::Partner])
    .with_ability(
        Ability::triggered(
            Trigger::enters(
                ObjectFilter::permanent()
                    .subtype("Mutant")
                    .subtype("Ninja")
                    .subtype("Turtle")
                    .you_control(),
            ),
            vec![],
            Effect::investigate(),
        )
        .with_text("Whenever a Mutant, Ninja, or Turtle you control enters, investigate."),
    )
}
