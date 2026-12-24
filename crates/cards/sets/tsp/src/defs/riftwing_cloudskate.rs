use crate::ids::RIFTWING_CLOUDSKATE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Riftwing Cloudskate: Flying
// When this creature enters, return target permanent to its owner's hand.
// Suspend 3—{1}{U} (Rather than cast this card from your hand, you may pay {1}{U} and exile it with three time counters on it. At the beginning of your upkeep, remove a time counter. When the last is removed, you may cast it without paying its mana cost. It has haste.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RIFTWING_CLOUDSKATE,
        "Riftwing Cloudskate",
        "{3}{U}{U}",
        &["Illusion"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(ObjectFilter::permanent())],
            Effect::ReturnToHand(Objects::Target(0)),
        )
        .with_text("When this creature enters, return target permanent to its owner's hand."),
    )
    .suspend(3, "{1}{U}")
}
