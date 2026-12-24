use crate::helpers::*;
use crate::ids::SHARED_DISCOVERY;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Shared Discovery: As an additional cost to cast this spell, tap four untapped creatures you control.
// Draw three cards.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SHARED_DISCOVERY, "Shared Discovery", "{U}")
        .with_ability(Ability::AdditionalCost(Cost::tap_matching(
            creatures_you_control(),
            4,
        )))
        .spell(vec![], Effect::draw(3))
}
