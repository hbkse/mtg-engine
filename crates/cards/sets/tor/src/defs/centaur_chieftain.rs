use crate::helpers::*;
use crate::ids::CENTAUR_CHIEFTAIN;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Centaur Chieftain: Haste
// Threshold — As long as there are seven or more cards in your graveyard, this creature has "When this creature enters, creatures you control get +1/+1 and gain trample until end of turn."
pub fn card() -> CardDefinition {
    CardDefinition::creature(CENTAUR_CHIEFTAIN, "Centaur Chieftain", "{3}{G}", &["Centaur"], 3, 3)
    .with_keywords(&[Keyword::Haste])
    .with_ability(threshold_has(Ability::when_enters(Effect::seq(vec![pump_team(1, 1), Effect::gain_keyword(Objects::Matching(creatures_you_control()), Keyword::Trample)])).with_text("When this creature enters, creatures you control get +1/+1 and gain trample until end of turn.")))
}
