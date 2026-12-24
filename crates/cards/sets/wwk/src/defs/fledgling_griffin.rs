use crate::helpers::*;
use crate::ids::FLEDGLING_GRIFFIN;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Fledgling Griffin: Landfall — Whenever a land you control enters, this creature gains flying until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FLEDGLING_GRIFFIN,
        "Fledgling Griffin",
        "{1}{W}",
        &["Griffin"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered(
            landfall(),
            vec![],
            Effect::gain_keyword(Objects::This, Keyword::Flying),
        )
        .with_text("Landfall — Whenever a land you control enters, this creature gains flying until end of turn."),
    )
}
