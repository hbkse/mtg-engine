use crate::helpers::*;
use crate::ids::ADMIRALS_ORDER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect};
use mtg_engine_core::target::TargetSpec;

// Admiral's Order: Raid — If you attacked this turn, you may pay {U} rather than pay this spell's mana cost.
// Counter target spell.
pub fn card() -> CardDefinition {
    CardDefinition::instant(ADMIRALS_ORDER, "Admiral's Order", "{1}{U}{U}")
        .with_ability(Ability::AlternativeCost {
            cost: cost("{U}"),
            condition: Some(Condition::you_attacked_this_turn()),
            additional: vec![],
            spend_only_mana_from: None,
        })
        .spell(vec![TargetSpec::spell()], Effect::counter(0))
}
