use crate::helpers::*;
use crate::ids::SIVVIS_RUSE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, DamageShield, DamageTo};
use mtg_engine_core::target::ObjectFilter;

// Sivvi's Ruse: If an opponent controls a Mountain and you control a Plains, you may cast this spell without paying its mana cost.
// Prevent all damage that would be dealt this turn to creatures you control.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SIVVIS_RUSE, "Sivvi's Ruse", "{2}{W}{W}")
        // Rule 118.9.
        .with_ability(Ability::AlternativeCost {
            cost: cost("{0}"),
            condition: Some(Condition::All(vec![
                one_exists(
                    ObjectFilter::permanent()
                        .subtype("Mountain")
                        .opponent_controls(),
                ),
                you_control_one(ObjectFilter::permanent().subtype("Plains")),
            ])),
            additional: vec![],
            spend_only_mana_from: None,
        })
        // Rule 615: creatures that arrive later are protected too.
        .spell(
            vec![],
            DamageShield::to(DamageTo::Each(creatures_you_control())).effect(),
        )
}
