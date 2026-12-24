use crate::helpers::*;
use crate::ids::REALM_SCORCHER_HELLKITE;
use mtg_engine_core::ability::Keyword::{Flying, Haste};
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, ManaProduce};
use mtg_engine_core::target::TargetSpec;

// Realm-Scorcher Hellkite: Bargain (You may sacrifice an artifact, enchantment, or token as you cast this spell.)
// Flying, haste
// When this creature enters, if it was bargained, add four mana in any combination of colors.
// {1}{R}: This creature deals 1 damage to any target.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        REALM_SCORCHER_HELLKITE,
        "Realm-Scorcher Hellkite",
        "{4}{R}{R}",
        &["Dragon"],
        4,
        6,
    )
    .with_ability(Ability::bargain())
    .with_keywords(&[Flying, Haste])
    .with_ability(
        Ability::triggered_if(
            Trigger::this_enters(),
            Condition::bargained(),
            vec![],
            Effect::produce(ManaProduce::any_combination(Amount::Fixed(4))),
        )
        .with_text("When this creature enters, if it was bargained, add four mana in any combination of colors."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{1}{R}")],
            vec![TargetSpec::any_target()],
            Effect::damage(1, 0),
        )
        .with_text("{1}{R}: This creature deals 1 damage to any target."),
    )
}
