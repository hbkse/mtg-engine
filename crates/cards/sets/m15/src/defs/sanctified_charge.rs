use crate::helpers::*;
use crate::ids::SANCTIFIED_CHARGE;
use mtg_engine_core::ability::Keyword::FirstStrike;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::Color;

// Sanctified Charge: Creatures you control get +2/+1 until end of turn. White creatures you control also gain first strike until end of turn. (They deal combat damage before creatures without first strike.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(SANCTIFIED_CHARGE, "Sanctified Charge", "{4}{W}").spell(
        vec![],
        Effect::seq(vec![
            pump_team(2, 1),
            Effect::gain_keyword(
                Objects::Matching(creatures_you_control().color(Color::White)),
                FirstStrike,
            ),
        ]),
    )
}
