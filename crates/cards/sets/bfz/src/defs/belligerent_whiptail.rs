use crate::helpers::*;
use crate::ids::BELLIGERENT_WHIPTAIL;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Belligerent Whiptail: Landfall — Whenever a land you control enters, this creature gains first strike until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BELLIGERENT_WHIPTAIL,
        "Belligerent Whiptail",
        "{3}{R}",
        &["Wurm"],
        4,
        2,
    )
    .with_ability(
        Ability::triggered(
            landfall(),
            vec![],
            Effect::gain_keyword(Objects::This, Keyword::FirstStrike),
        )
        .with_text("Landfall — Whenever a land you control enters, this creature gains first strike until end of turn."),
    )
}
