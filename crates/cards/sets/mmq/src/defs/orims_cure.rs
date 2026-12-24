use crate::helpers::*;
use crate::ids::ORIMS_CURE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect};
use mtg_engine_core::mana::ManaCost;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Orim's Cure: If you control a Plains, you may tap an untapped creature you control rather than pay this spell's mana cost.
// Prevent the next 4 damage that would be dealt to any target this turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(ORIMS_CURE, "Orim's Cure", "{1}{W}")
        // Rule 118.9.
        .with_ability(Ability::AlternativeCost {
            cost: ManaCost::default(),
            condition: Some(control_at_least(
                ObjectFilter::permanent().subtype("Plains"),
                1,
            )),
            additional: vec![Cost::tap_matching(
                ObjectFilter::creature().you_control(),
                1,
            )],
            spend_only_mana_from: None,
        })
        .spell(
            vec![TargetSpec::any_target()],
            Effect::prevent_next_damage_to_target(0, Amount::Fixed(4)),
        )
}
