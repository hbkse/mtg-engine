use crate::ids::GLORIFIER_OF_DUSK;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Glorifier of Dusk: Pay 2 life: This creature gains flying until end of turn.
// Pay 2 life: This creature gains vigilance until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GLORIFIER_OF_DUSK,
        "Glorifier of Dusk",
        "{3}{W}{W}",
        &["Vampire", "Soldier"],
        4,
        4,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::PayLife(2)],
            vec![],
            Effect::gain_keyword(Objects::This, Keyword::Flying),
        )
        .with_text("Pay 2 life: This creature gains flying until end of turn."),
    )
    .with_ability(
        Ability::activated(
            vec![Cost::PayLife(2)],
            vec![],
            Effect::gain_keyword(Objects::This, Keyword::Vigilance),
        )
        .with_text("Pay 2 life: This creature gains vigilance until end of turn."),
    )
}
