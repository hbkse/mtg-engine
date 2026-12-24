use crate::helpers::*;
use crate::ids::EAST_WIND_AVATAR;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// East Wind Avatar: Flying, vigilance
// Alliance — Whenever another creature you control enters, this creature gets +1/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        EAST_WIND_AVATAR,
        "East Wind Avatar",
        "{3}{W}",
        &["Bird", "Spirit", "Avatar"],
        2,
        4,
    )
    .with_keywords(&[Flying, Vigilance])
    .with_ability(
        Ability::triggered(another_creature_enters(), vec![], Effect::pump_self(1, 0))
            .with_text("Alliance — Whenever another creature you control enters, this creature gets +1/+0 until end of turn."),
    )
}
