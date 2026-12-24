use crate::helpers::*;
use crate::ids::CUNNING_ADVISOR;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::target::TargetSpec;

// Cunning Advisor: {T}: Target opponent discards a card. Activate only during your turn, before attackers are declared.
pub fn card() -> CardDefinition {
    CardDefinition::creature(CUNNING_ADVISOR, "Cunning Advisor", "{3}{B}", &["Human", "Advisor"], 1, 1).with_ability(before_attackers_on_your_turn(Ability::activated(vec![Cost::Tap], vec![TargetSpec::opponent()], discard_for(1, PlayerRef::Target(0)))).with_text("{T}: Target opponent discards a card. Activate only during your turn, before attackers are declared."))
}
