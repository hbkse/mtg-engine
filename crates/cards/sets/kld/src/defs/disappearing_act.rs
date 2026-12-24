use crate::ids::DISAPPEARING_ACT;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Disappearing Act: As an additional cost to cast this spell, return a permanent you control to its owner's hand.
// Counter target spell.
pub fn card() -> CardDefinition {
    CardDefinition::instant(DISAPPEARING_ACT, "Disappearing Act", "{1}{U}{U}")
        .with_ability(Ability::AdditionalCost(Cost::return_permanent(
            ObjectFilter::permanent().you_control(),
        )))
        .spell(vec![TargetSpec::spell()], Effect::counter(0))
}
