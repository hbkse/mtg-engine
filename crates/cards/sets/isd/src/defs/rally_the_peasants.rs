use crate::helpers::*;
use crate::ids::RALLY_THE_PEASANTS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;

// Rally the Peasants: Creatures you control get +2/+0 until end of turn.
// Flashback {2}{R} (You may cast this card from your graveyard for its flashback cost. Then exile it.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(RALLY_THE_PEASANTS, "Rally the Peasants", "{2}{W}")
        .with_ability(Ability::flashback("{2}{R}"))
        .spell(vec![], pump_team(2, 0))
}
