use crate::helpers::*;
use crate::ids::THWART;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::ManaCost;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Thwart: You may return three Islands you control to their owner's hand rather than pay this spell's mana cost.
// Counter target spell.
pub fn card() -> CardDefinition {
    CardDefinition::instant(THWART, "Thwart", "{2}{U}{U}")
        .spell(vec![TargetSpec::spell()], Effect::counter(0))
        // Rule 118.9: an alternative cost.
        .with_ability(Ability::AlternativeCost {
            cost: ManaCost::default(),
            condition: None,
            additional: vec![Cost::return_permanents(
                ObjectFilter::permanent().subtype("Island").you_control(),
                3,
            )],
            spend_only_mana_from: None,
        })
}
