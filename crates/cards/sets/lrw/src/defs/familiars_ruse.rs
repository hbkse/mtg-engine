use crate::helpers::*;
use crate::ids::FAMILIARS_RUSE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Familiar's Ruse: As an additional cost to cast this spell, return a creature you control to its owner's hand.
// Counter target spell.
pub fn card() -> CardDefinition {
    CardDefinition::instant(FAMILIARS_RUSE, "Familiar's Ruse", "{U}{U}")
        .with_ability(Ability::AdditionalCost(Cost::ReturnMatching {
            filter: creatures_you_control(),
            count: 1,
        }))
        .spell(vec![TargetSpec::spell()], Effect::counter(0))
}
