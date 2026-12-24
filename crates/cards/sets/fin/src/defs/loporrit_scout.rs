use crate::helpers::another_creature_enters;
use crate::ids::LOPORRIT_SCOUT;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Loporrit Scout: Whenever another creature you control enters, this creature gets +1/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LOPORRIT_SCOUT,
        "Loporrit Scout",
        "{2}{G}",
        &["Rabbit", "Scout"],
        3,
        2,
    )
    .with_ability(
        Ability::triggered(another_creature_enters(), vec![], Effect::pump_self(1, 1))
            .with_text("Whenever another creature you control enters, this creature gets +1/+1 until end of turn."),
    )
}
