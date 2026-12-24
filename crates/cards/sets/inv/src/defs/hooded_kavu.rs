use crate::helpers::*;
use crate::ids::HOODED_KAVU;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Hooded Kavu: {B}: This creature gains fear until end of turn. (It can't be blocked except by artifact creatures and/or black creatures.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(HOODED_KAVU, "Hooded Kavu", "{2}{R}", &["Kavu"], 2, 2).with_ability(
        Ability::activated(
            vec![mana("{B}")],
            vec![],
            Effect::gain_keyword(Objects::This, Keyword::Fear),
        )
        .with_text("{B}: This creature gains fear until end of turn. (It can't be blocked except by artifact creatures and/or black creatures.)"),
    )
}
