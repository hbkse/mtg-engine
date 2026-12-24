use crate::ids::SUN_CE_YOUNG_CONQUERER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Sun Ce, Young Conquerer: Horsemanship (This creature can't be blocked except by creatures with horsemanship.)
// When Sun Ce enters, you may return target creature to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SUN_CE_YOUNG_CONQUERER,
        "Sun Ce, Young Conquerer",
        "{3}{U}{U}",
        &["Human", "Soldier"],
        3,
        3,
    )
    .legendary()
    .with_keywords(&[Keyword::Horsemanship])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::creature()],
            Effect::Optional {
                effect: Box::new(Effect::ReturnToHand(Objects::Target(0))),
            },
        )
        .with_text("When Sun Ce enters, you may return target creature to its owner's hand."),
    )
}
