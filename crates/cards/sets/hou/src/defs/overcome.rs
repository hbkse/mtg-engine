use crate::helpers::*;
use crate::ids::OVERCOME;
use mtg_engine_core::ability::Keyword::Trample;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Overcome: Creatures you control get +2/+2 and gain trample until end of turn. (Each of those creatures can deal excess combat damage to the player or planeswalker it's attacking.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(OVERCOME, "Overcome", "{3}{G}{G}").spell(
        vec![],
        Effect::seq(vec![
            pump_team(2, 2),
            Effect::gain_keyword(Objects::Matching(creatures_you_control()), Trample),
        ]),
    )
}
