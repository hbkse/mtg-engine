use crate::helpers::*;
use crate::ids::FOXFIRE_OAK;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Foxfire Oak: {R/G}{R/G}{R/G}: This creature gets +3/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FOXFIRE_OAK,
        "Foxfire Oak",
        "{5}{G}",
        &["Treefolk", "Shaman"],
        3,
        6,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{R/G}{R/G}{R/G}")],
            vec![],
            Effect::pump_self(3, 0),
        )
        .with_text("{R/G}{R/G}{R/G}: This creature gets +3/+0 until end of turn."),
    )
}
