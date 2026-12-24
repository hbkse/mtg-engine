use crate::helpers::*;
use crate::ids::STREAM_HOPPER;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Stream Hopper: {U/R}: This creature gains flying until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(STREAM_HOPPER, "Stream Hopper", "{U/R}", &["Goblin"], 1, 1)
        .with_ability(
            Ability::activated(
                vec![mana("{U/R}")],
                vec![],
                Effect::gain_keyword(Objects::This, Keyword::Flying),
            )
            .with_text("{U/R}: This creature gains flying until end of turn."),
        )
}
