use crate::helpers::*;
use crate::ids::PSYCHIC_PICKPOCKET;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Psychic Pickpocket: When this creature enters, it connives. When it connives this way, return up to one target nonland permanent to its owner's hand. (To have a creature connive, draw a card, then discard a card. If you discarded a nonland card, put a +1/+1 counter on that creature.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PSYCHIC_PICKPOCKET,
        "Psychic Pickpocket",
        "{4}{U}",
        &["Octopus", "Rogue"],
        3,
        2,
    )
    .with_ability(
        // Rule 701.50f: a creature always connives, even when it can't draw
        // or discard, so the reflexive trigger isn't gated.
        Ability::when_enters(Effect::seq(vec![
            Effect::connive(),
            Effect::ReflexiveTrigger {
                targets: vec![TargetSpec::object(nonland_permanent()).optional()],
                effect: Box::new(Effect::ReturnToHand(Objects::Target(0))),
            },
        ]))
        .with_text("When this creature enters, it connives. When it connives this way, return up to one target nonland permanent to its owner's hand."),
    )
}
