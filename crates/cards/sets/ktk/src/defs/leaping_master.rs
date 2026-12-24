use crate::helpers::*;
use crate::ids::LEAPING_MASTER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Leaping Master: {2}{W}: This creature gains flying until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LEAPING_MASTER,
        "Leaping Master",
        "{1}{R}",
        &["Human", "Monk"],
        2,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{2}{W}")],
            vec![],
            Effect::gain_keyword(Objects::This, Keyword::Flying),
        )
        .with_text("{2}{W}: This creature gains flying until end of turn."),
    )
}
