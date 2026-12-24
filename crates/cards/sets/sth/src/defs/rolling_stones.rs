use crate::ids::ROLLING_STONES;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Rolling Stones: Wall creatures can attack as though they didn't have defender.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(ROLLING_STONES, "Rolling Stones", "{1}{W}").with_ability(
        Ability::Static(StaticAbility::AttackAsThoughNoDefender {
            filter: ObjectFilter::creature().subtype("Wall"),
        }),
    )
}
