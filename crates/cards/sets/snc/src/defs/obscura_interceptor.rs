use crate::ids::OBSCURA_INTERCEPTOR;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Obscura Interceptor: Flash
// Lifelink
// When this creature enters, it connives. When it connives this way, return up to one target spell to its owner's hand. (To have a creature connive, draw a card, then discard a card. If you discarded a nonland card, put a +1/+1 counter on that creature.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        OBSCURA_INTERCEPTOR,
        "Obscura Interceptor",
        "{1}{W}{U}{B}",
        &["Octopus", "Wizard"],
        3,
        1,
    )
    .with_keywords(&[Keyword::Flash, Keyword::Lifelink])
    .with_ability(
        // Rule 701.50f: a creature always connives, so the reflexive trigger
        // isn't gated.
        Ability::when_enters(Effect::seq(vec![
            Effect::connive(),
            Effect::ReflexiveTrigger {
                targets: vec![TargetSpec::object(ObjectFilter::spell()).optional()],
                effect: Box::new(Effect::ReturnToHand(Objects::Target(0))),
            },
        ]))
        .with_text("When this creature enters, it connives. When it connives this way, return up to one target spell to its owner's hand."),
    )
}
