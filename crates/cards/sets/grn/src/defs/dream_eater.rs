use crate::helpers::*;
use crate::ids::DREAM_EATER;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Dream Eater: Flash
// Flying
// When this creature enters, surveil 4. When you do, you may return target nonland permanent an opponent controls to its owner's hand. (To surveil 4, look at the top four cards of your library, then put any number of them into your graveyard and the rest on top of your library in any order.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DREAM_EATER,
        "Dream Eater",
        "{4}{U}{U}",
        &["Nightmare", "Sphinx"],
        4,
        3,
    )
    .with_keywords(&[Flash, Flying])
    .with_ability(
        Ability::when_enters(Effect::seq(vec![
            Effect::surveil(4),
            // Rule 603.12: a reflexive trigger, its target chosen after the
            // surveil; "you may" is the optional return.
            Effect::ReflexiveTrigger {
                targets: vec![TargetSpec::object(nonland_permanent().opponent_controls())],
                effect: Box::new(Effect::Optional {
                    effect: Box::new(Effect::ReturnToHand(Objects::Target(0))),
                }),
            },
        ]))
        .with_text("When this creature enters, surveil 4. When you do, you may return target nonland permanent an opponent controls to its owner's hand."),
    )
}
