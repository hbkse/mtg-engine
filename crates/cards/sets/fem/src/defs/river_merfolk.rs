use crate::helpers::*;
use crate::ids::RIVER_MERFOLK;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// River Merfolk: {U}: This creature gains mountainwalk until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(RIVER_MERFOLK, "River Merfolk", "{U}{U}", &["Merfolk"], 2, 1)
        .with_ability(
            Ability::activated(
                vec![mana("{U}")],
                vec![],
                Effect::gain_keyword(Objects::This, Keyword::Mountainwalk),
            )
            .with_text("{U}: This creature gains mountainwalk until end of turn."),
        )
}
