use crate::helpers::*;
use crate::ids::DASHING_BLOODSUCKER;
use mtg_engine_core::ability::{Ability, Keyword::Lifelink};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Dashing Bloodsucker: Eerie — Whenever an enchantment you control enters and whenever you fully unlock a Room, this creature gets +2/+0 and gains lifelink until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DASHING_BLOODSUCKER,
        "Dashing Bloodsucker",
        "{3}{B}",
        &["Vampire", "Warrior"],
        2,
        5,
    )
    .with_ability(
        Ability::triggered(
            eerie(),
            vec![],
            Effect::seq(vec![
                Effect::pump_self(2, 0),
                Effect::gain_keyword(Objects::This, Lifelink),
            ]),
        )
        .with_text("Eerie — Whenever an enchantment you control enters and whenever you fully unlock a Room, this creature gets +2/+0 and gains lifelink until end of turn."),
    )
}
