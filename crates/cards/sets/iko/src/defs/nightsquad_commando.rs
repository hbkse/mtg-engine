use crate::helpers::*;
use crate::ids::NIGHTSQUAD_COMMANDO;
use crate::token_ids;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Nightsquad Commando: When this creature enters, if you attacked this turn, create a 1/1 white Human Soldier creature token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(NIGHTSQUAD_COMMANDO, "Nightsquad Commando", "{2}{B}", &["Human", "Soldier"], 2, 3)
    .with_ability(raid_etb(Effect::create_tokens(token("iko", token_ids::HUMAN_SOLDIER_1_1_WHITE), 1)).with_text("When this creature enters, if you attacked this turn, create a 1/1 white Human Soldier creature token."))
}
