use crate::helpers::*;
use crate::ids::SCAMPERING_SCORCHER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Scampering Scorcher: When this creature enters, create two 1/1 red Elemental creature tokens. Elementals you control gain haste until end of turn. (They can attack and {T} this turn.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SCAMPERING_SCORCHER,
        "Scampering Scorcher",
        "{3}{R}",
        &["Elemental"],
        1,
        1,
    )
    .with_ability(
        Ability::when_enters(Effect::seq(vec![
            Effect::create_tokens(token("m20", token_ids::ELEMENTAL_1_1_RED), 2),
            // Rule 611.2c: the Elementals there as it resolves.
            Effect::gain_keyword(
                Objects::Matching(creatures_you_control().subtype("Elemental")),
                Haste,
            ),
        ]))
        .with_text("When this creature enters, create two 1/1 red Elemental creature tokens. Elementals you control gain haste until end of turn."),
    )
}
