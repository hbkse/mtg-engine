use crate::ids::WITHERING_BOON;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Withering Boon: As an additional cost to cast this spell, pay 3 life.
// Counter target creature spell.
pub fn card() -> CardDefinition {
    CardDefinition::instant(WITHERING_BOON, "Withering Boon", "{1}{B}")
        .with_ability(Ability::AdditionalCost(Cost::PayLife(3)))
        .spell(vec![TargetSpec::creature_spell()], Effect::counter(0))
}
