use crate::helpers::*;
use crate::ids::WINGMANTLE_CHAPLAIN;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};

// Wingmantle Chaplain: Defender
// When this creature enters, create a 1/1 white Bird creature token with flying for each creature with defender you control.
// Whenever another creature you control with defender enters, create a 1/1 white Bird creature token with flying.
pub fn card() -> CardDefinition {
    let bird = || token("dmu", token_ids::BIRD_1_1_WHITE);
    CardDefinition::creature(
        WINGMANTLE_CHAPLAIN,
        "Wingmantle Chaplain",
        "{3}{W}",
        &["Human", "Cleric"],
        0,
        3,
    )
    .with_keywords(&[Keyword::Defender])
    .with_ability(
        Ability::when_enters(Effect::create_tokens_for(
            PlayerRef::Controller,
            bird(),
            count(creatures_you_control().with_keyword(Keyword::Defender)),
        ))
        .with_text("When this creature enters, create a 1/1 white Bird creature token with flying for each creature with defender you control."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::enters(
                creatures_you_control()
                    .with_keyword(Keyword::Defender)
                    .other(),
            ),
            vec![],
            Effect::create_tokens(bird(), 1),
        )
        .with_text("Whenever another creature you control with defender enters, create a 1/1 white Bird creature token with flying."),
    )
}
