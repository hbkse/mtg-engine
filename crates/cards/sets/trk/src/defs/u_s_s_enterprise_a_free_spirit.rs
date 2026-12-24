use crate::helpers::*;
use crate::ids::U_S_S_ENTERPRISE_A_FREE_SPIRIT;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// U.S.S. Enterprise-A, Free Spirit: Ward {2}
// When U.S.S. Enterprise-A enters, create three 1/1 red Officer creature tokens.
// Station (Tap another creature you control: Put charge counters equal to its power on this Spacecraft. Station only as a sorcery. It's an artifact creature at 6+.)
// 6+ | Flying, lifelink
pub fn card() -> CardDefinition {
    CardDefinition::artifact(
        U_S_S_ENTERPRISE_A_FREE_SPIRIT,
        "U.S.S. Enterprise-A, Free Spirit",
        "{3}{W}{W}",
    )
    .legendary()
    .with_subtypes(&["Spacecraft"])
    .with_pt(5, 5)
    .with_ability(Ability::ward("{2}", 0))
    .with_ability(
        Ability::when_enters(Effect::create_tokens(token("trk", token_ids::OFFICER), 3)).with_text(
            "When U.S.S. Enterprise-A enters, create three 1/1 red Officer creature tokens.",
        ),
    )
    .with_ability(Ability::station())
    .station_symbol(
        6,
        vec![
            Ability::Keyword(Keyword::Flying),
            Ability::Keyword(Keyword::Lifelink),
        ],
        true,
    )
}
