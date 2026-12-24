use crate::ids::GANDALF_SPARK_STARTER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Gandalf, Spark Starter: Reach
// When Gandalf enters, he deals 3 damage divided as you choose among one, two, or three targets.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GANDALF_SPARK_STARTER,
        "Gandalf, Spark Starter",
        "{4}{R}{R}",
        &["Avatar", "Wizard"],
        4,
        3,
    )
    .legendary()
    .with_keywords(&[Keyword::Reach])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::any_target().divided_among_at_most(3, 3)],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::EachTarget,
                amount: Amount::Listings,
            },
        )
        .with_text("When Gandalf enters, he deals 3 damage divided as you choose among one, two, or three targets."),
    )
}
