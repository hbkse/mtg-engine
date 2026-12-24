use crate::helpers::*;
use crate::ids::CELEBRITY_FENCER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;

// Celebrity Fencer: Alliance — Whenever another creature you control enters, put a +1/+1 counter on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CELEBRITY_FENCER,
        "Celebrity Fencer",
        "{3}{W}",
        &["Elf", "Druid"],
        3,
        2,
    )
    .with_ability(
        Ability::triggered(
            another_creature_enters(),
            vec![],
            plus_one_counter(Objects::This),
        )
        .with_text("Alliance — Whenever another creature you control enters, put a +1/+1 counter on this creature."),
    )
}
