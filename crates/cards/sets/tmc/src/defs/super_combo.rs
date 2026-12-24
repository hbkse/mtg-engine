use crate::helpers::*;
use crate::ids::SUPER_COMBO;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Quantity;
use mtg_engine_core::target::TargetSpec;

// Super Combo: Replicate {2} (When you cast this spell, copy it for each time you paid its replicate cost. You may choose new targets for the copies.)
// Target creature you control deals damage equal to its power to target creature an opponent controls.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SUPER_COMBO, "Super Combo", "{1}{G}")
        .with_ability(Ability::replicate("{2}"))
        .spell(
            vec![
                TargetSpec::creature().you_control(),
                TargetSpec::creature().opponent_controls(),
            ],
            deals_its(0, 1, Quantity::Power),
        )
}
