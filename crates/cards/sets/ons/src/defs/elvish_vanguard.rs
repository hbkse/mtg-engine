use crate::helpers::*;
use crate::ids::ELVISH_VANGUARD;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Elvish Vanguard: Whenever another Elf enters, put a +1/+1 counter on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ELVISH_VANGUARD,
        "Elvish Vanguard",
        "{1}{G}",
        &["Elf", "Warrior"],
        1,
        1,
    )
    .with_ability(
        Ability::triggered(
            Trigger::enters(of_type("Elf").other()),
            vec![],
            Effect::plus_one_counters_on_self(1),
        )
        .with_text("Whenever another Elf enters, put a +1/+1 counter on this creature."),
    )
}
