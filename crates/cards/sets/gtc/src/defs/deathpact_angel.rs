use crate::helpers::*;
use crate::ids::DEATHPACT_ANGEL;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Deathpact Angel: Flying
// When this creature dies, create a 1/1 white and black Cleric creature token. It has "{3}{W}{B}{B}, {T}, Sacrifice this token: Return a card named Deathpact Angel from your graveyard to the battlefield."
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DEATHPACT_ANGEL,
        "Deathpact Angel",
        "{3}{W}{B}{B}",
        &["Angel"],
        5,
        5,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::when_dies(Effect::create_tokens(
            token("gtc", token_ids::CLERIC_1_1_WHITE_BLACK),
            1,
        ))
        .with_text("When this creature dies, create a 1/1 white and black Cleric creature token. It has \"{3}{W}{B}{B}, {T}, Sacrifice this token: Return a card named Deathpact Angel from your graveyard to the battlefield.\""),
    )
}
