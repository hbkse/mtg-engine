use crate::helpers::*;
use crate::ids::U_S_S_CERRITOS_FOLLOWING_UP;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// U.S.S. Cerritos, Following Up: When U.S.S. Cerritos enters, create two 1/1 red Officer creature tokens.
// Station (Tap another creature you control: Put charge counters equal to its power on this Spacecraft. Station only as a sorcery. It's an artifact creature at 6+.)
// 6+ | Flying
pub fn card() -> CardDefinition {
    CardDefinition::artifact(
        U_S_S_CERRITOS_FOLLOWING_UP,
        "U.S.S. Cerritos, Following Up",
        "{5}",
    )
    .legendary()
    .with_subtypes(&["Spacecraft"])
    .with_pt(4, 4)
    .with_ability(
        Ability::when_enters(Effect::create_tokens(token("trk", token_ids::OFFICER), 2))
            .with_text("When U.S.S. Cerritos enters, create two 1/1 red Officer creature tokens."),
    )
    .with_ability(Ability::station())
    .station_symbol(6, vec![Ability::Keyword(Keyword::Flying)], true)
}
