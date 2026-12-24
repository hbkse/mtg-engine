use crate::helpers::*;
use crate::ids::SURRAKAR_MARAUDER;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Surrakar Marauder: Landfall — Whenever a land you control enters, this creature gains intimidate until end of turn. (It can't be blocked except by artifact creatures and/or creatures that share a color with it.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SURRAKAR_MARAUDER,
        "Surrakar Marauder",
        "{1}{B}",
        &["Surrakar"],
        2,
        1,
    )
    .with_ability(
        Ability::triggered(
            landfall(),
            vec![],
            Effect::gain_keyword(Objects::This, Keyword::Intimidate),
        )
        .with_text("Landfall — Whenever a land you control enters, this creature gains intimidate until end of turn. (It can't be blocked except by artifact creatures and/or creatures that share a color with it.)"),
    )
}
