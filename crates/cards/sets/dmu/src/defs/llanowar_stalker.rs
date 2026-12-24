use crate::helpers::*;
use crate::ids::LLANOWAR_STALKER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Llanowar Stalker: Whenever another creature you control enters, this creature gets +1/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LLANOWAR_STALKER,
        "Llanowar Stalker",
        "{G}",
        &["Elf", "Warrior"],
        1,
        1,
    )
    .with_ability(
        Ability::triggered(
            another_creature_enters(),
            vec![],
            Effect::pump_self(1, 0),
        )
        .with_text("Whenever another creature you control enters, this creature gets +1/+0 until end of turn."),
    )
}
