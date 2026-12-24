use crate::helpers::*;
use crate::ids::FLAMING_FIST;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Flaming Fist: Commander creatures you own have "Whenever this creature attacks, it gains double strike until end of turn."
pub fn card() -> CardDefinition {
    background(FLAMING_FIST, "Flaming Fist", "{2}{W}").with_ability(commander_creatures_have(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![],
            Effect::gain_keyword(Objects::This, Keyword::DoubleStrike),
        )
        .with_text("Whenever this creature attacks, it gains double strike until end of turn."),
    ))
}
