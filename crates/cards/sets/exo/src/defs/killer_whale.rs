use crate::helpers::*;
use crate::ids::KILLER_WHALE;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Killer Whale: {U}: This creature gains flying until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(KILLER_WHALE, "Killer Whale", "{3}{U}{U}", &["Whale"], 3, 5)
        .with_ability(
            Ability::activated(
                vec![mana("{U}")],
                vec![],
                Effect::gain_keyword(Objects::This, Keyword::Flying),
            )
            .with_text("{U}: This creature gains flying until end of turn."),
        )
}
