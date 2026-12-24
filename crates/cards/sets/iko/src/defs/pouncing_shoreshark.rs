use crate::helpers::*;
use crate::ids::POUNCING_SHORESHARK;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Pouncing Shoreshark: Mutate {3}{U} (If you cast this spell for its mutate cost, put it over or under target non-Human creature you own. They mutate into the creature on top plus all abilities from under it.)
// Flash
// Whenever this creature mutates, you may return target creature an opponent controls to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        POUNCING_SHORESHARK,
        "Pouncing Shoreshark",
        "{4}{U}",
        &["Shark", "Beast"],
        4,
        3,
    )
    .mutate("{3}{U}")
    .with_keywords(&[Keyword::Flash])
    .with_ability(
        Ability::triggered(
            Trigger::this_mutates(),
            vec![TargetSpec::object(opponents_creature())],
            Effect::Optional {
                effect: Box::new(Effect::ReturnToHand(Objects::Target(0))),
            },
        )
        .with_text("Whenever this creature mutates, you may return target creature an opponent controls to its owner's hand."),
    )
}
