use crate::helpers::*;
use crate::ids::IVORY_CRANE_NETSUKE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Ivory Crane Netsuke: At the beginning of your upkeep, if you have seven or more cards in hand, you gain 4 life.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(IVORY_CRANE_NETSUKE, "Ivory Crane Netsuke", "{2}")
.with_ability(Ability::triggered_if(Trigger::your_upkeep(), cards_in_hand_at_least(7), vec![], Effect::gain_life(4)).with_text("At the beginning of your upkeep, if you have seven or more cards in hand, you gain 4 life."))
}
