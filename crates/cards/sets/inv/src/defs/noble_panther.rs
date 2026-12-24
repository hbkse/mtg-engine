use crate::helpers::*;
use crate::ids::NOBLE_PANTHER;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Noble Panther: {1}: This creature gains first strike until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(NOBLE_PANTHER, "Noble Panther", "{1}{G}{W}", &["Cat"], 3, 3)
        .with_ability(
            Ability::activated(
                vec![mana("{1}")],
                vec![],
                Effect::gain_keyword(Objects::This, Keyword::FirstStrike),
            )
            .with_text("{1}: This creature gains first strike until end of turn."),
        )
}
