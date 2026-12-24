use crate::ids::MEDICINE_RUNNER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Medicine Runner: When this creature enters, you may remove a counter from target permanent.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MEDICINE_RUNNER,
        "Medicine Runner",
        "{1}{G/W}",
        &["Elf", "Cleric"],
        2,
        1,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::permanent()],
            Effect::Optional {
                effect: Box::new(Effect::RemoveCountersOfAnyKind {
                    from: Objects::Target(0),
                    count: Amount::Fixed(1),
                }),
            },
        )
        .with_text("When this creature enters, you may remove a counter from target permanent."),
    )
}
