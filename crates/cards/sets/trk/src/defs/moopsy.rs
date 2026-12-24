use crate::helpers::*;
use crate::ids::MOOPSY;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Moopsy: Deathtouch
// {2}: This creature gains reach until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(MOOPSY, "Moopsy", "{G}", &["Beast"], 1, 1)
        .with_keywords(&[Keyword::Deathtouch])
        .with_ability(
            Ability::activated(
                vec![mana("{2}")],
                vec![],
                Effect::gain_keyword(Objects::This, Keyword::Reach),
            )
            .with_text("{2}: This creature gains reach until end of turn."),
        )
}
