use crate::ids::VIRULENT_SLIVER;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Virulent Sliver: All Sliver creatures have poisonous 1. (Whenever a Sliver deals combat damage to a player, that player gets a poison counter. A player with ten or more poison counters loses the game.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(VIRULENT_SLIVER, "Virulent Sliver", "{G}", &["Sliver"], 1, 1)
        // Rule 702.70a: every Sliver on the battlefield, whoever controls it.
        .with_ability(Ability::Static(StaticAbility::GrantAbility {
            filter: ObjectFilter::creature().subtype("Sliver"),
            ability: Box::new(Ability::poisonous(1)),
        }))
}
