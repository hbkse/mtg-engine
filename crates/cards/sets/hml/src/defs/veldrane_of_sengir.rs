use crate::helpers::*;
use crate::ids::VELDRANE_OF_SENGIR;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Veldrane of Sengir: {1}{B}{B}: Veldrane gets -3/-0 and gains forestwalk until end of turn. (It can't be blocked as long as defending player controls a Forest.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VELDRANE_OF_SENGIR,
        "Veldrane of Sengir",
        "{5}{B}{B}",
        &["Human", "Rogue"],
        5,
        5,
    )
    .legendary()
    .with_ability(
        Ability::activated(
            vec![mana("{1}{B}{B}")],
            vec![],
            Effect::seq(vec![
                Effect::pump_self(-3, 0),
                Effect::gain_ability(Objects::This, Ability::landwalk_of_type("Forest")),
            ]),
        )
        .with_text("{1}{B}{B}: Veldrane gets -3/-0 and gains forestwalk until end of turn."),
    )
}
