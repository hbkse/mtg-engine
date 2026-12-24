use crate::ids::CUNNING_GIANT;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Cunning Giant: If this creature is unblocked, you may have it assign its combat damage to a creature defending player controls.
pub fn card() -> CardDefinition {
    CardDefinition::creature(CUNNING_GIANT, "Cunning Giant", "{5}{R}", &["Giant"], 4, 4)
        .with_ability(
            // An exception to rule 510.1b.
            Ability::Static(StaticAbility::AssignUnblockedDamageToACreature {
                filter: ObjectFilter::attached_self(),
            }),
        )
}
