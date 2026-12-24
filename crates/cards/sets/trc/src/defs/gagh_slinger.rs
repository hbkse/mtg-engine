use crate::helpers::*;
use crate::ids::GAGH_SLINGER;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Gagh Slinger: Klingon spells and Warrior spells you cast cost {1} less to cast.
// Whenever another Klingon or Warrior you control enters, this creature deals 1 damage to each opponent.
pub fn card() -> CardDefinition {
    CardDefinition::creature(GAGH_SLINGER, "Gagh Slinger", "{2}{R}", &["Klingon", "Warrior"], 3, 2)
        // One list: a spell that's both costs {1} less, not {2}.
        .with_ability(Ability::Static(StaticAbility::CostReduction {
            spells: ObjectFilter::spell()
                .subtype("Klingon")
                .subtype("Warrior"),
            amount: 1,
            per: None,
        }))
        .with_ability(
            Ability::triggered(
                Trigger::enters(
                    ObjectFilter::permanent()
                        .subtype("Klingon")
                        .subtype("Warrior")
                        .you_control()
                        .other(),
                ),
                vec![],
                damage_each_opponent(1),
            )
            .with_text("Whenever another Klingon or Warrior you control enters, this creature deals 1 damage to each opponent."),
        )
}
