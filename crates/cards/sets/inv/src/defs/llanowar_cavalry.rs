use crate::helpers::*;
use crate::ids::LLANOWAR_CAVALRY;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Llanowar Cavalry: {W}: This creature gains vigilance until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LLANOWAR_CAVALRY,
        "Llanowar Cavalry",
        "{2}{G}",
        &["Human", "Soldier"],
        1,
        4,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{W}")],
            vec![],
            Effect::gain_keyword(Objects::This, Keyword::Vigilance),
        )
        .with_text("{W}: This creature gains vigilance until end of turn."),
    )
}
