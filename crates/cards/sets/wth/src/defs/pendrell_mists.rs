use crate::helpers::*;
use crate::ids::PENDRELL_MISTS;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Pendrell Mists: All creatures have "At the beginning of your upkeep, sacrifice this creature unless you pay {1}."
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(PENDRELL_MISTS, "Pendrell Mists", "{3}{U}").with_ability(
        Ability::Static(StaticAbility::GrantAbility {
            filter: ObjectFilter::creature(),
            ability: Box::new(upkeep_sacrifice_unless_pay(
                "{1}",
                "At the beginning of your upkeep, sacrifice this creature unless you pay {1}.",
            )),
        }),
    )
}
