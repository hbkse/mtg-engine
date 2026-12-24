use crate::ids::GASTAL_THRILLSEEKER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Gastal Thrillseeker: Start your engines! (If you have no speed, it starts at 1. It increases once on each of your turns when an opponent loses life. Max speed is 4.)
// When this creature enters, it deals 1 damage to target opponent and you gain 1 life.
// Max speed — This creature has deathtouch and haste.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GASTAL_THRILLSEEKER,
        "Gastal Thrillseeker",
        "{B}{R}",
        &["Lizard", "Berserker"],
        2,
        3,
    )
    .with_ability(Ability::start_your_engines())
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::opponent()],
            Effect::seq(vec![Effect::damage(1, 0), Effect::gain_life(1)]),
        )
        .with_text(
            "When this creature enters, it deals 1 damage to target opponent and you gain 1 life.",
        ),
    )
    .with_ability(Ability::max_speed(Ability::Keyword(Keyword::Deathtouch)))
    .with_ability(Ability::max_speed(Ability::Keyword(Keyword::Haste)))
}
