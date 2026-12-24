use crate::helpers::*;
use crate::ids::BOLT_BEND;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Bolt Bend: This spell costs {3} less to cast if you control a creature with power 4 or greater. Change the target of target spell or ability with a single target.
pub fn card() -> CardDefinition {
    CardDefinition::instant(BOLT_BEND, "Bolt Bend", "{3}{R}")
        .with_ability(Ability::CostsLess {
            amount: 3,
            per: None,
            condition: Some(ferocious()),
        })
        .spell(
            vec![TargetSpec::spell_or_ability_with_single_target()],
            Effect::change_target(0),
        )
}
