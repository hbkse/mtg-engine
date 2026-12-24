use crate::ids::ZHAO_ZILONG_TIGER_GENERAL;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Zhao Zilong, Tiger General: Horsemanship (This creature can't be blocked except by creatures with horsemanship.)
// Whenever Zhao Zilong blocks, it gets +1/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ZHAO_ZILONG_TIGER_GENERAL,
        "Zhao Zilong, Tiger General",
        "{3}{W}{W}",
        &["Human", "Soldier", "Warrior"],
        3,
        3,
    )
    .legendary()
    .with_keywords(&[Keyword::Horsemanship])
    .with_ability(
        Ability::triggered(
            Trigger::Blocks {
                what: ObjectFilter::attached_self(),
                each_creature: false,
                blocked: None,
            },
            vec![],
            Effect::pump_self(1, 1),
        )
        .with_text("Whenever Zhao Zilong blocks, it gets +1/+1 until end of turn."),
    )
}
