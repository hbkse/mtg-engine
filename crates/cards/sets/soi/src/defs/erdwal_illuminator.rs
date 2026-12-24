use crate::ids::ERDWAL_ILLUMINATOR;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::*;

// Erdwal Illuminator: Flying
// Whenever you investigate for the first time each turn, investigate an additional time.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ERDWAL_ILLUMINATOR, "Erdwal Illuminator", "{1}{U}", &["Spirit"], 1, 3)
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::triggered(
                Trigger::investigates_first_time_each_turn(Who::You),
                vec![],
                Effect::investigate(),
            )
            .with_text("Whenever you investigate for the first time each turn, investigate an additional time."),
        )
}
