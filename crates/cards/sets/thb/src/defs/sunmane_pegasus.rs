use crate::helpers::*;
use crate::ids::SUNMANE_PEGASUS;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Sunmane Pegasus: Flying
// {1}{W}: This creature gains vigilance and lifelink until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SUNMANE_PEGASUS,
        "Sunmane Pegasus",
        "{3}{W}",
        &["Pegasus"],
        2,
        3,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::activated(
            vec![mana("{1}{W}")],
            vec![],
            Effect::seq(vec![
                Effect::gain_keyword(Objects::This, Keyword::Vigilance),
                Effect::gain_keyword(Objects::This, Keyword::Lifelink),
            ]),
        )
        .with_text("{1}{W}: This creature gains vigilance and lifelink until end of turn."),
    )
}
