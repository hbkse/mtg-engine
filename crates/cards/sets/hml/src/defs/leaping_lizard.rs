use crate::helpers::*;
use crate::ids::LEAPING_LIZARD;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;

// Leaping Lizard: {1}{G}: This creature gets -0/-1 and gains flying until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LEAPING_LIZARD,
        "Leaping Lizard",
        "{1}{G}{G}",
        &["Lizard"],
        2,
        3,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{1}{G}")],
            vec![],
            pump_and_grant(Objects::This, 0, -1, Keyword::Flying),
        )
        .with_text("{1}{G}: This creature gets -0/-1 and gains flying until end of turn."),
    )
}
