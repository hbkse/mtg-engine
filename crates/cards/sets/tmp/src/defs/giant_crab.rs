use crate::helpers::*;
use crate::ids::GIANT_CRAB;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Giant Crab: {U}: This creature gains shroud until end of turn. (It can't be the target of spells or abilities.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(GIANT_CRAB, "Giant Crab", "{4}{U}", &["Crab"], 3, 3).with_ability(
        Ability::activated(
            vec![mana("{U}")],
            vec![],
            Effect::gain_keyword(Objects::This, Keyword::Shroud),
        )
        .with_text("{U}: This creature gains shroud until end of turn."),
    )
}
