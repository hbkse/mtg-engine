use crate::helpers::*;
use crate::ids::KITHKIN_ZEPHYRNAUT;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Kithkin Zephyrnaut: Kinship — At the beginning of your upkeep, you may look at the top card of your library. If it shares a creature type with this creature, you may reveal it. If you do, this creature gets +2/+2 and gains flying and vigilance until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KITHKIN_ZEPHYRNAUT,
        "Kithkin Zephyrnaut",
        "{2}{W}",
        &["Kithkin", "Soldier"],
        2,
        2,
    )
    .with_ability(kinship(
        Effect::seq(vec![
            Effect::pump_self(2, 2),
            Effect::gain_keyword(Objects::This, Keyword::Flying),
            Effect::gain_keyword(Objects::This, Keyword::Vigilance),
        ]),
        "Kinship — At the beginning of your upkeep, you may look at the top card of your library. If it shares a creature type with this creature, you may reveal it. If you do, this creature gets +2/+2 and gains flying and vigilance until end of turn.",
    ))
}
