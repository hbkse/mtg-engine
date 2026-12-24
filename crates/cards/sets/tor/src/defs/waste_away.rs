use crate::ids::WASTE_AWAY;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Waste Away: As an additional cost to cast this spell, discard a card.
// Target creature gets -5/-5 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(WASTE_AWAY, "Waste Away", "{4}{B}")
        .with_ability(Ability::AdditionalCost(Cost::DiscardCard))
        .spell(vec![TargetSpec::creature()], Effect::pump(0, -5, -5))
}
