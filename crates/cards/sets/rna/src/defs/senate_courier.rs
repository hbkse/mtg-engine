use crate::helpers::*;
use crate::ids::SENATE_COURIER;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Senate Courier: Flying
// {1}{W}: This creature gains vigilance until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SENATE_COURIER, "Senate Courier", "{2}{U}", &["Bird"], 1, 4)
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::activated(
                vec![mana("{1}{W}")],
                vec![],
                Effect::gain_keyword(Objects::This, Keyword::Vigilance),
            )
            .with_text("{1}{W}: This creature gains vigilance until end of turn."),
        )
}
