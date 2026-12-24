use crate::helpers::*;
use crate::ids::RANGERS_AETHERHIVE;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Rangers' Aetherhive: Vigilance
// Whenever you activate an exhaust ability, create a 1/1 colorless Thopter artifact creature token with flying.
// Crew 1 (Tap any number of creatures you control with total power 1 or more: This Vehicle becomes an artifact creature until end of turn.)
pub fn card() -> CardDefinition {
    CardDefinition::artifact(RANGERS_AETHERHIVE, "Rangers' Aetherhive", "{1}{G}{U}")
        .with_subtypes(&["Vehicle"])
        .with_pt(3, 5)
        .with_keywords(&[Keyword::Vigilance])
        .with_ability(
            Ability::triggered(
                Trigger::activates_exhaust(Who::You),
                vec![],
                Effect::create_tokens(token("dft", token_ids::THOPTER_1_1_COLORLESS), 1),
            )
            .with_text("Whenever you activate an exhaust ability, create a 1/1 colorless Thopter artifact creature token with flying."),
        )
        .with_ability(Ability::crew(1))
}
