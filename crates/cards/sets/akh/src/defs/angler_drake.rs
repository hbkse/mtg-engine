use crate::ids::ANGLER_DRAKE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Angler Drake: Flying
// When this creature enters, you may return target creature to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ANGLER_DRAKE, "Angler Drake", "{4}{U}{U}", &["Drake"], 4, 4)
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::creature()],
                Effect::Optional {
                    effect: Box::new(Effect::ReturnToHand(Objects::Target(0))),
                },
            )
            .with_text(
                "When this creature enters, you may return target creature to its owner's hand.",
            ),
        )
}
