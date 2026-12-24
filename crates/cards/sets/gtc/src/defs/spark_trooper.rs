use crate::ids::SPARK_TROOPER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::turn::Step;

// Spark Trooper: Trample, lifelink, haste
// At the beginning of the end step, sacrifice this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SPARK_TROOPER,
        "Spark Trooper",
        "{1}{R}{R}{W}",
        &["Elemental", "Soldier"],
        6,
        1,
    )
    .with_keywords(&[Keyword::Trample, Keyword::Lifelink, Keyword::Haste])
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::End, Who::Any),
            vec![],
            Effect::sacrifice(Objects::This),
        )
        .with_text("At the beginning of the end step, sacrifice this creature."),
    )
}
